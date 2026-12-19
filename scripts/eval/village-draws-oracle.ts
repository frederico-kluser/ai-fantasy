/**
 * Independent BigInt oracle of the village addressed draws (TEM-02) and the
 * checker of eval/village/draws/reference.json. The oracle repeats the address
 * layout and Philox4x32-10 with 64-bit integers, so it does not share the
 * 16-bit-half arithmetic of the engine. Tests use it offline and without a
 * clock; nothing here runs in the product.
 */
import { isDeepStrictEqual } from "node:util";

import { z } from "zod";

import {
  DRAW_DOMAINS,
  drawVillage,
  encodeDrawAddress,
  philox4x32_10,
  type DrawAddress,
  type DrawKey,
  type DrawSpec,
  type PhiloxCounter,
  type PhiloxKey,
  type PhiloxOutput,
} from "@ai-fantasy/engine";

const MASK = 0xffffffffn;
const MULTIPLIER_0 = 0xd2511f53n;
const MULTIPLIER_1 = 0xcd9e8d57n;
const WEYL_0 = 0x9e3779b9n;
const WEYL_1 = 0xbb67ae85n;
const U32_RANGE = 4_294_967_296;
const MAX_BOUND = 2_147_483_648;

const DOMAIN_CODES: Record<string, number> = {
  SHARED_SHOCK: 0,
  DIRECT_CHOICE: 1,
  CONDITIONED_CHOICE: 2,
  PRIVATE_SEARCH: 3,
  TIE_BREAK: 4,
  ENCOUNTER: 5,
};

function oracleRound(counter: readonly bigint[], key: readonly bigint[]): readonly bigint[] {
  const product0 = MULTIPLIER_0 * (counter[0] ?? 0n);
  const product1 = MULTIPLIER_1 * (counter[2] ?? 0n);
  const high0 = (product0 >> 32n) & MASK;
  const low0 = product0 & MASK;
  const high1 = (product1 >> 32n) & MASK;
  const low1 = product1 & MASK;
  return [
    (high1 ^ (counter[1] ?? 0n) ^ (key[0] ?? 0n)) & MASK,
    low1,
    (high0 ^ (counter[3] ?? 0n) ^ (key[1] ?? 0n)) & MASK,
    low0,
  ];
}

/** The oracle's Philox4x32-10 over 64-bit BigInt products. */
export function oraclePhilox(counter: readonly number[], key: readonly number[]): PhiloxOutput {
  let c: readonly bigint[] = counter.map((word) => BigInt(word) & MASK);
  let k0 = BigInt(key[0] ?? 0) & MASK;
  let k1 = BigInt(key[1] ?? 0) & MASK;
  for (let round = 0; round < 10; round += 1) {
    c = oracleRound(c, [k0, k1]);
    k0 = (k0 + WEYL_0) & MASK;
    k1 = (k1 + WEYL_1) & MASK;
  }
  return [Number(c[0] ?? 0n), Number(c[1] ?? 0n), Number(c[2] ?? 0n), Number(c[3] ?? 0n)];
}

/** The oracle's address encoding, with the same fixed field layout. */
export function oracleAddress(address: DrawAddress, attempt: number): PhiloxCounter {
  const code = DOMAIN_CODES[address.domain] ?? -1;
  const word0 =
    (((address.version & 3) << 30) |
      ((attempt & 0x3f) << 24) |
      ((address.position & 0xffff) << 8) |
      (code & 0xff)) >>>
    0;
  const word1 = (((address.cause & 0xffffff) << 8) | (address.purpose & 0xff)) >>> 0;
  return [word0, word1, address.entity >>> 0, address.instant >>> 0];
}

function pick(weights: readonly number[], value: number): number {
  let remaining = value;
  let index = 0;
  for (const weight of weights) {
    remaining -= weight;
    if (remaining < 0) break;
    index += 1;
  }
  return index;
}

/** The oracle's draw: the same rejection rule over BigInt products. */
export function oracleDraw(
  key: DrawKey,
  address: DrawAddress,
  spec: DrawSpec,
  rejectionLimit: number,
): { readonly outcome: number; readonly attempt: number; readonly value: number } | null {
  const weights = spec.kind === "WEIGHTED" ? spec.weights : [];
  const bound =
    spec.kind === "UNIFORM" ? spec.bound : weights.reduce((total, weight) => total + weight, 0);
  const ceiling = U32_RANGE - (U32_RANGE % bound);
  for (let attempt = 0; attempt < rejectionLimit; attempt += 1) {
    const word = oraclePhilox(oracleAddress(address, attempt), [key.low, key.high])[0];
    if (word < ceiling) {
      const value = word % bound;
      return {
        outcome: spec.kind === "UNIFORM" ? value : pick(weights, value),
        attempt,
        value: word,
      };
    }
  }
  return null;
}

function sameWords(first: readonly number[], second: readonly number[]): boolean {
  return first.length === second.length && first.every((word, index) => word === second[index]);
}

interface WordState {
  value: number;
}

function nextWord(state: WordState): number {
  state.value = (Math.imul(state.value, 1664525) + 1013904223) >>> 0;
  return state.value;
}

/** Counts mismatches of the engine's Philox against the BigInt oracle. */
export function countPhiloxMismatches(count: number): number {
  const state: WordState = { value: 20261219 };
  let mismatches = 0;
  for (let index = 0; index < count; index += 1) {
    const counter: PhiloxCounter = [
      nextWord(state),
      nextWord(state),
      nextWord(state),
      nextWord(state),
    ];
    const key: PhiloxKey = [nextWord(state), nextWord(state)];
    if (!sameWords(philox4x32_10(counter, key), oraclePhilox(counter, key))) mismatches += 1;
  }
  return mismatches;
}

function randomAddress(state: WordState): DrawAddress {
  return {
    version: 1,
    domain: DRAW_DOMAINS[nextWord(state) % DRAW_DOMAINS.length] ?? "SHARED_SHOCK",
    purpose: nextWord(state) % 256,
    entity: nextWord(state),
    instant: nextWord(state),
    cause: nextWord(state) % 16_777_216,
    position: nextWord(state) % 65_536,
  };
}

/** Counts mismatches of the engine's address encoding against the BigInt layout. */
export function countAddressMismatches(count: number): number {
  const state: WordState = { value: 20261220 };
  let mismatches = 0;
  for (let index = 0; index < count; index += 1) {
    const address = randomAddress(state);
    const attempt = nextWord(state) % 64;
    const encoded = encodeDrawAddress(address, attempt);
    if (!encoded.ok || !sameWords(encoded.value, oracleAddress(address, attempt))) mismatches += 1;
  }
  return mismatches;
}

function randomSpec(state: WordState): DrawSpec {
  if (nextWord(state) % 2 === 0) {
    const bounds = [1, 2, 10, 100, 2_147_483_648, 1_073_741_825];
    return { kind: "UNIFORM", bound: bounds[nextWord(state) % bounds.length] ?? 10 };
  }
  const weights: number[] = Array.from({ length: 5 }, () => nextWord(state) % 5);
  if (weights.reduce((sum, weight) => sum + weight, 0) === 0) weights[0] = 1;
  return { kind: "WEIGHTED", weights };
}

/** Counts mismatches of complete draws (outcome, attempt and word) against the oracle. */
export function countDrawMismatches(count: number): number {
  const state: WordState = { value: 20261221 };
  let mismatches = 0;
  for (let index = 0; index < count; index += 1) {
    const key: DrawKey = { low: nextWord(state), high: nextWord(state) };
    const address = randomAddress(state);
    const spec = randomSpec(state);
    const engine = drawVillage(key, address, spec, 64);
    const oracle = oracleDraw(key, address, spec, 64);
    const agree =
      engine.ok && oracle !== null
        ? engine.value.outcome === oracle.outcome &&
          engine.value.receipt.attempt === oracle.attempt &&
          engine.value.receipt.value === oracle.value
        : !engine.ok && oracle === null;
    if (!agree) mismatches += 1;
  }
  return mismatches;
}

const wordSchema = z.int().min(0).max(4_294_967_295);
const keySchema = z.strictObject({ low: wordSchema, high: wordSchema });
const addressSchema = z.strictObject({
  version: z.int(),
  domain: z.enum(DRAW_DOMAINS),
  purpose: z.int().min(0).max(255),
  entity: wordSchema,
  instant: wordSchema,
  cause: z.int().min(0).max(16_777_215),
  position: z.int().min(0).max(65_535),
});
const specSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("UNIFORM"), bound: z.int().min(1).max(MAX_BOUND) }),
  z.strictObject({ kind: z.literal("WEIGHTED"), weights: z.array(z.int().min(0).max(MAX_BOUND)) }),
]);
const resultSchema = z.union([
  z.strictObject({ ok: z.literal(true), outcome: z.int(), receipt: z.unknown() }),
  z.strictObject({ ok: z.literal(false), error: z.string() }),
]);
const philoxVectorSchema = z.strictObject({
  name: z.string(),
  source: z.string().optional(),
  counter: z.tuple([wordSchema, wordSchema, wordSchema, wordSchema]),
  key: z.tuple([wordSchema, wordSchema]),
  output: z.tuple([wordSchema, wordSchema, wordSchema, wordSchema]),
  publishedFirstWord: z.string().optional(),
});
const drawVectorSchema = z.strictObject({
  name: z.string(),
  key: keySchema,
  address: addressSchema,
  spec: specSchema,
  rejectionLimit: z.int().min(1).max(64),
  result: resultSchema,
});
const referenceSchema = z.strictObject({
  format: z.literal("village-draws-reference-v1"),
  date: z.string(),
  generator: z.string(),
  source: z.string(),
  notes: z.string(),
  philox: z.array(philoxVectorSchema),
  draws: z.array(drawVectorSchema),
});

type PhiloxVector = z.infer<typeof philoxVectorSchema>;
type DrawVector = z.infer<typeof drawVectorSchema>;

function hexWord(word: number): string {
  return word.toString(16).padStart(8, "0");
}

function checkPhiloxVector(vector: PhiloxVector): readonly string[] {
  const problems: string[] = [];
  const engine = philox4x32_10(vector.counter, vector.key);
  const oracle = oraclePhilox(vector.counter, vector.key);
  if (!sameWords(engine, vector.output)) problems.push(`${vector.name}: engine Philox differs`);
  if (!sameWords(oracle, vector.output)) problems.push(`${vector.name}: oracle Philox differs`);
  if (vector.publishedFirstWord !== undefined && hexWord(engine[0]) !== vector.publishedFirstWord) {
    problems.push(`${vector.name}: published first word differs`);
  }
  return problems;
}

function checkDrawVector(vector: DrawVector): readonly string[] {
  const problems: string[] = [];
  const result = drawVillage(vector.key, vector.address, vector.spec, vector.rejectionLimit);
  if (!result.ok) {
    if (vector.result.ok) return [`${vector.name}: acceptance differs`];
    if (result.error !== vector.result.error) problems.push(`${vector.name}: error differs`);
    return problems;
  }
  if (!vector.result.ok) return [`${vector.name}: acceptance differs`];
  if (result.value.outcome !== vector.result.outcome)
    problems.push(`${vector.name}: outcome differs`);
  if (!isDeepStrictEqual(result.value.receipt, vector.result.receipt)) {
    problems.push(`${vector.name}: receipt differs`);
  }
  return problems;
}

/** Returns every disagreement between the reference file, the engine and the oracle. */
export function checkReference(raw: unknown): readonly string[] {
  const parsed = referenceSchema.safeParse(raw);
  if (!parsed.success) return [`reference shape: ${parsed.error.message}`];
  return [
    ...parsed.data.philox.flatMap(checkPhiloxVector),
    ...parsed.data.draws.flatMap(checkDrawVector),
  ];
}
