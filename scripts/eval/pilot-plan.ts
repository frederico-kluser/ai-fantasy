/** Immutable design of VIL-03. No reserve population is generated here. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";
import { hashState, type DrawKey, type YearDensity } from "@ai-fantasy/engine";
import { z } from "zod";

const raw = readFileSync(new URL("../../eval/village/performance/pilot-v1.json", import.meta.url));
export const pilotHash = "6908db271033c143a9516282fead3a2255ff7ad4323d1d0d5ac4222689a171fa";
if (createHash("sha256").update(raw).digest("hex") !== pilotHash)
  throw new Error("PILOT_PLAN_CHANGED");

const positive = z.int().positive();
const schema = z.strictObject({
  version: z.literal(1),
  registeredAt: z.iso.datetime(),
  base: z.string().length(40),
  engine: z.string(),
  presets: z.string(),
  profile: z.string(),
  days: z.literal(365),
  branch: z.literal(181),
  crisis: z.literal(120),
  populations: z.tuple([z.literal(100), z.literal(200), z.literal(300)]),
  densities: z.tuple([
    z.literal("QUIET"),
    z.literal("ROUTINE"),
    z.literal("FAIR"),
    z.literal("CRISIS"),
  ]),
  repeats: z.literal(5),
  orderSeed: positive,
  pilotLow: positive,
  warmupLow: positive,
  high: positive,
  limits: z.strictObject({
    wallMs: positive,
    cpuMs: positive,
    restoreMs: positive,
    memoryMiB: positive,
    diskMiB: positive,
    segmentMiB: positive,
    perInstant: positive,
    perBatch: positive,
    children: positive,
    maxWave: positive,
    phases: positive,
  }),
});
export const profile = schema.parse(JSON.parse(raw.toString("utf8")));

export interface Cell {
  readonly population: number;
  readonly density: YearDensity;
  readonly key: DrawKey;
}

function openings(base: number, high = profile.high): Cell[] {
  return profile.densities.flatMap((density, i) =>
    profile.populations.map((population) => ({
      population,
      density,
      key: { low: base + 1000 * i + population, high },
    })),
  );
}

/** Future one-way allocation of seeds. The experiment is not opened by enumerating identities. */
export function reserveBlocks() {
  return openings(970000, 7705);
}

function rank({ population, density }: Cell) {
  return hashState({ seed: profile.orderSeed, population, density });
}

function compare(a: Cell, b: Cell) {
  return rank(a) < rank(b) ? -1 : Number(rank(a) > rank(b));
}

function round(cells: Cell[], r: number) {
  const base = cells.map((cell, i) => ({
    id: `Y${cell.key.low}-R${r + 1}`,
    round: r + 1,
    cell,
    diagnosticFirst: (i + r) % 2 === 1,
  }));
  return [...base.slice(r), ...base.slice(0, r)];
}

/** Alternate the order within each opening and rotate cell order between rounds. */
export function pilotPlan() {
  const cells = openings(profile.pilotLow).sort(compare);
  const warmups = openings(profile.warmupLow).sort(compare);
  const pairs = Array.from({ length: profile.repeats }, (_, r) => round(cells, r)).flat();
  return { cells, warmups, pairs };
}
export type Pair = ReturnType<typeof pilotPlan>["pairs"][number];

/** Reject foreign families before calibration, including any new density or population. */
export function requirePilot(input: unknown) {
  if (!pilotPlan().cells.some((cell) => isDeepStrictEqual(cell, input)))
    throw new Error("PILOT_FAMILY");
  return true;
}

const completed = z.strictObject({
  id: z.string(),
  status: z.literal("completed"),
  ms: z.number().nonnegative().max(profile.limits.wallMs),
  source: z.literal("pilot"),
});

/** Admission to calibration is stricter than descriptive reporting. Keep all attempts on failure. */
export function requireMeasurements(input: unknown) {
  const { pairs } = pilotPlan();
  const samples = z.array(completed).length(pairs.length).parse(input);
  if (samples.some((row, i) => row.id !== pairs[i]?.id)) throw new Error("PILOT_ORDER");
  return true;
}
