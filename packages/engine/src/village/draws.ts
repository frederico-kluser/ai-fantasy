/**
 * Addressed village draws (TEM-02, ADR 0035): every occasion has a stable
 * address and its draw is a pure function of the campaign key and that address,
 * so changing the iteration order, inserting a passive read or performing a
 * discarded private search attempt never shifts another draw. The address has
 * 2 bits of version, 8 of domain, 8 of purpose, 32 of entity, 32 of campaign
 * second, 24 of semantic occurrence from the stable cause, 16 of local position
 * and 6 of rejection attempt; a value that does not fit is refused before any
 * truncation. Receipts keep the purpose, bound, support, mass, rejection limit,
 * winning attempt and next address of each draw.
 */
import { pickWeighted } from "../rng/outcomes.ts";
import { MAX_DRAW_BOUND } from "../rng/uniform.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { philox4x32_10, type PhiloxCounter } from "./philox.ts";

/** Version of the village draw address and generator (the two high bits of word 0). */
export const DRAW_ADDRESS_VERSION = 1;

/** Maximum number of rejection attempts of one draw (the 6-bit attempt field). */
export const MAX_DRAW_ATTEMPTS = 64;

/** Stable domains of village draws: shared shocks, choices, private search and ties. */
export const DRAW_DOMAINS = [
  "SHARED_SHOCK",
  "DIRECT_CHOICE",
  "CONDITIONED_CHOICE",
  "PRIVATE_SEARCH",
  "TIE_BREAK",
  "ENCOUNTER",
] as const;

/** A domain of a village draw. */
export type DrawDomain = (typeof DRAW_DOMAINS)[number];

const DOMAIN_CODES: Readonly<Record<DrawDomain, number>> = {
  SHARED_SHOCK: 0,
  DIRECT_CHOICE: 1,
  CONDITIONED_CHOICE: 2,
  PRIVATE_SEARCH: 3,
  TIE_BREAK: 4,
  ENCOUNTER: 5,
};

/** The 64-bit campaign (or shared experimental) key of the draws. */
export interface DrawKey {
  readonly low: number;
  readonly high: number;
}

/**
 * Address of one village draw. `purpose` and `cause` are stable numeric codes:
 * `cause` is the semantic occurrence of the entity in that second derived from
 * a stable cause, never the insertion position in a queue.
 */
export interface DrawAddress {
  readonly version: number;
  readonly domain: DrawDomain;
  readonly purpose: number;
  readonly entity: number;
  readonly instant: number;
  readonly cause: number;
  readonly position: number;
}

/** An expected failure of a village draw, as a value. */
export type DrawError =
  | "INVALID_KEY"
  | "INVALID_ADDRESS"
  | "UNSUPPORTED_ADDRESS_VERSION"
  | "ADDRESS_OVERFLOW"
  | "INVALID_BOUND"
  | "INVALID_WEIGHTS"
  | "INVALID_REJECTION_LIMIT"
  | "REJECTION_LIMIT_EXCEEDED"
  | "DRAW_CONFLICT";

/** What a draw chooses from: a uniform range or a weighted list of options. */
export type DrawSpec =
  | { readonly kind: "UNIFORM"; readonly bound: number }
  | { readonly kind: "WEIGHTED"; readonly weights: readonly number[] };

/** The eligible outcomes of a draw and their total mass. */
export type DrawSupport =
  | { readonly kind: "UNIFORM"; readonly count: number }
  | { readonly kind: "WEIGHTED"; readonly indices: readonly number[] };

/** The recorded outcome of one draw, with every address and rule that produced it. */
export interface DrawReceipt {
  readonly key: DrawKey;
  readonly address: DrawAddress;
  readonly spec: DrawSpec;
  readonly rejectionLimit: number;
  /** Index of the accepted word (0 = first; rejected attempts consume the lower ones). */
  readonly attempt: number;
  /** Acceptance ceiling of a 32-bit word for this bound. */
  readonly ceiling: number;
  /** The accepted 32-bit word. */
  readonly value: number;
  /** The applied outcome: the uniform value or the weighted option index. */
  readonly outcome: number;
  readonly support: DrawSupport;
  /** Bound of a uniform draw or total weight of a weighted one. */
  readonly mass: number;
  /** Next address of the same occasion, or null when the 16-bit position is exhausted. */
  readonly nextAddress: DrawAddress | null;
}

/** The outcome and the receipt of one draw. */
export interface DrawResult {
  readonly outcome: number;
  readonly receipt: DrawReceipt;
}

const MAX_U32 = 4_294_967_295;
const MAX_PURPOSE = 255;
const MAX_CAUSE = 16_777_215;
const MAX_POSITION = 65_535;
const MAX_ATTEMPT = 63;
const U32_RANGE = 4_294_967_296;

function inRange(value: number, max: number): boolean {
  return Number.isSafeInteger(value) && value >= 0 && value <= max;
}

function domainCode(domain: DrawDomain): number | undefined {
  return DOMAIN_CODES[domain];
}

function keyProblem(key: DrawKey): DrawError | null {
  return inRange(key.low, MAX_U32) && inRange(key.high, MAX_U32) ? null : "INVALID_KEY";
}

function addressProblem(address: DrawAddress): DrawError | null {
  if (address.version !== DRAW_ADDRESS_VERSION) return "UNSUPPORTED_ADDRESS_VERSION";
  if (domainCode(address.domain) === undefined) return "INVALID_ADDRESS";
  const fields: readonly (readonly [number, number])[] = [
    [address.purpose, MAX_PURPOSE],
    [address.entity, MAX_U32],
    [address.instant, MAX_U32],
    [address.cause, MAX_CAUSE],
    [address.position, MAX_POSITION],
  ];
  for (const [value, max] of fields) {
    if (!Number.isSafeInteger(value)) return "INVALID_ADDRESS";
    if (value < 0 || value > max) return "ADDRESS_OVERFLOW";
  }
  return null;
}

/**
 * Encodes an address and its rejection attempt into the four little-endian
 * words of the Philox counter: word 0 = version, attempt, position, domain;
 * word 1 = cause, purpose; word 2 = entity; word 3 = instant.
 */
export function encodeDrawAddress(
  address: DrawAddress,
  attempt = 0,
): Result<PhiloxCounter, DrawError> {
  const problem = addressProblem(address);
  if (problem !== null) return err(problem);
  if (!inRange(attempt, MAX_ATTEMPT)) return err("ADDRESS_OVERFLOW");
  const code = domainCode(address.domain);
  if (code === undefined) return err("INVALID_ADDRESS");
  const word0 =
    (((address.version & 3) << 30) |
      ((attempt & MAX_ATTEMPT) << 24) |
      ((address.position & MAX_POSITION) << 8) |
      (code & MAX_PURPOSE)) >>>
    0;
  const word1 = (((address.cause & MAX_CAUSE) << 8) | (address.purpose & MAX_PURPOSE)) >>> 0;
  return ok([word0, word1, address.entity >>> 0, address.instant >>> 0]);
}

/** Builds an address of the current version; the draw validates every field. */
export function drawAddress(input: Omit<DrawAddress, "version">): DrawAddress {
  return { version: DRAW_ADDRESS_VERSION, ...input };
}

interface SpecInfo {
  readonly bound: number;
  readonly support: DrawSupport;
}

function uniformInfo(bound: number): Result<SpecInfo, DrawError> {
  if (bound < 1 || !inRange(bound, MAX_DRAW_BOUND)) return err("INVALID_BOUND");
  return ok({ bound, support: { kind: "UNIFORM", count: bound } });
}

function validWeight(weight: number): boolean {
  return Number.isSafeInteger(weight) && weight >= 0;
}

function weightedInfo(weights: readonly number[]): Result<SpecInfo, DrawError> {
  let total = 0;
  const indices: number[] = [];
  for (const [index, weight] of weights.entries()) {
    if (!validWeight(weight)) return err("INVALID_WEIGHTS");
    total += weight;
    if (total > MAX_DRAW_BOUND) return err("INVALID_WEIGHTS");
    if (weight > 0) indices.push(index);
  }
  if (total === 0) return err("INVALID_WEIGHTS");
  return ok({ bound: total, support: { kind: "WEIGHTED", indices } });
}

function inspectSpec(spec: DrawSpec): Result<SpecInfo, DrawError> {
  return spec.kind === "UNIFORM" ? uniformInfo(spec.bound) : weightedInfo(spec.weights);
}

function validRejectionLimit(limit: number): boolean {
  return Number.isSafeInteger(limit) && limit >= 1 && limit <= MAX_DRAW_ATTEMPTS;
}

interface PreparedDraw {
  readonly key: DrawKey;
  readonly address: DrawAddress;
  readonly spec: DrawSpec;
  readonly rejectionLimit: number;
  readonly bound: number;
  readonly ceiling: number;
  readonly support: DrawSupport;
}

function prepareDraw(
  key: DrawKey,
  address: DrawAddress,
  spec: DrawSpec,
  rejectionLimit: number,
): Result<PreparedDraw, DrawError> {
  if (keyProblem(key) !== null) return err("INVALID_KEY");
  const addressError = addressProblem(address);
  if (addressError !== null) return err(addressError);
  if (!validRejectionLimit(rejectionLimit)) return err("INVALID_REJECTION_LIMIT");
  const info = inspectSpec(spec);
  if (!info.ok) return info;
  const ceiling = U32_RANGE - (U32_RANGE % info.value.bound);
  return ok({
    key,
    address,
    spec,
    rejectionLimit,
    bound: info.value.bound,
    ceiling,
    support: info.value.support,
  });
}

function copySpec(spec: DrawSpec): DrawSpec {
  return spec.kind === "UNIFORM"
    ? { kind: "UNIFORM", bound: spec.bound }
    : { kind: "WEIGHTED", weights: [...spec.weights] };
}

function nextAddress(address: DrawAddress): DrawAddress | null {
  return address.position >= MAX_POSITION ? null : { ...address, position: address.position + 1 };
}

function outcomeOf(prepared: PreparedDraw, value: number): number {
  return prepared.spec.kind === "UNIFORM" ? value : pickWeighted(prepared.spec.weights, value);
}

function receiptOf(
  prepared: PreparedDraw,
  attempt: number,
  word: number,
  outcome: number,
): DrawReceipt {
  return {
    key: { low: prepared.key.low, high: prepared.key.high },
    address: prepared.address,
    spec: copySpec(prepared.spec),
    rejectionLimit: prepared.rejectionLimit,
    attempt,
    ceiling: prepared.ceiling,
    value: word,
    outcome,
    support: prepared.support,
    mass: prepared.bound,
    nextAddress: nextAddress(prepared.address),
  };
}

/**
 * Draws from the address; the result is a pure function of the key, address,
 * spec and rejection limit. A read or preview calls this without recording
 * anything; the draw does not consume any shared cursor.
 */
export function drawVillage(
  key: DrawKey,
  address: DrawAddress,
  spec: DrawSpec,
  rejectionLimit = MAX_DRAW_ATTEMPTS,
): Result<DrawResult, DrawError> {
  const prepared = prepareDraw(key, address, spec, rejectionLimit);
  if (!prepared.ok) return prepared;
  for (let attempt = 0; attempt < prepared.value.rejectionLimit; attempt += 1) {
    const counter = encodeDrawAddress(address, attempt);
    if (!counter.ok) return err(counter.error);
    const word = philox4x32_10(counter.value, [key.low, key.high])[0];
    if (word >= prepared.value.ceiling) continue;
    const outcome = outcomeOf(prepared.value, word % prepared.value.bound);
    return ok({ outcome, receipt: receiptOf(prepared.value, attempt, word, outcome) });
  }
  return err("REJECTION_LIMIT_EXCEEDED");
}

/** Receipts claimed so far, in canonical address order. */
export interface DrawLedger {
  readonly receipts: readonly DrawReceipt[];
}

/** The result of claiming one draw: whether it was new and the ledger after it. */
export interface DrawClaim {
  readonly ledger: DrawLedger;
  readonly receipt: DrawReceipt;
  readonly first: boolean;
}

/** An empty ledger. */
export function emptyDrawLedger(): DrawLedger {
  return { receipts: [] };
}

function compareLeadingFields(first: DrawAddress, second: DrawAddress): number {
  const fields: readonly (readonly [number, number])[] = [
    [first.instant, second.instant],
    [first.entity, second.entity],
    [first.cause, second.cause],
    [first.position, second.position],
  ];
  for (const [left, right] of fields) {
    if (left !== right) return left < right ? -1 : 1;
  }
  return 0;
}

/** Orders addresses by a fixed field sequence: instant, entity, cause, position, domain, purpose, version. */
export function compareDrawAddresses(first: DrawAddress, second: DrawAddress): number {
  const leading = compareLeadingFields(first, second);
  if (leading !== 0) return leading;
  if (first.domain !== second.domain) return first.domain < second.domain ? -1 : 1;
  if (first.purpose !== second.purpose) return first.purpose < second.purpose ? -1 : 1;
  if (first.version !== second.version) return first.version < second.version ? -1 : 1;
  return 0;
}

function sameSpec(first: DrawSpec, second: DrawSpec): boolean {
  if (first.kind === "UNIFORM" && second.kind === "UNIFORM") return first.bound === second.bound;
  if (first.kind === "WEIGHTED" && second.kind === "WEIGHTED") {
    return (
      first.weights.length === second.weights.length &&
      first.weights.every((weight, index) => weight === second.weights[index])
    );
  }
  return false;
}

function sameRequest(existing: DrawReceipt, current: DrawReceipt): boolean {
  return (
    existing.key.low === current.key.low &&
    existing.key.high === current.key.high &&
    existing.rejectionLimit === current.rejectionLimit &&
    sameSpec(existing.spec, current.spec)
  );
}

/**
 * Claims the draw at an address: the first claim records the receipt, an
 * identical repeat returns the same receipt and ledger, and a different
 * request at the same address is a DRAW_CONFLICT.
 */
export function claimDraw(
  ledger: DrawLedger,
  key: DrawKey,
  address: DrawAddress,
  spec: DrawSpec,
  rejectionLimit = MAX_DRAW_ATTEMPTS,
): Result<DrawClaim, DrawError> {
  const drawn = drawVillage(key, address, spec, rejectionLimit);
  if (!drawn.ok) return drawn;
  const existing = ledger.receipts.find(
    (receipt) => compareDrawAddresses(receipt.address, address) === 0,
  );
  if (existing !== undefined) {
    return sameRequest(existing, drawn.value.receipt)
      ? ok({ ledger, receipt: existing, first: false })
      : err("DRAW_CONFLICT");
  }
  const receipts = [...ledger.receipts, drawn.value.receipt].sort((first, second) =>
    compareDrawAddresses(first.address, second.address),
  );
  return ok({ ledger: { receipts }, receipt: drawn.value.receipt, first: true });
}
