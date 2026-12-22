/** Recorded private inputs and result of a v1 risk comparison (MEN-04, ADR 0079). */
import { z } from "zod";
import { BP_SCALE } from "../domain/math.ts";
import type { DeepReadonly } from "../presets/primitives.ts";
import type { Instant } from "./calendar.ts";
import { drawKeySchema } from "./checkpoint-state-schema.ts";
import type { DrawReceipt } from "./draws.ts";
import type { VillageOutlook } from "./outcomes.ts";
import type { VillageValues } from "./values.ts";

const id = z.uint32();
const positive = id.positive();
const bp = z.int().min(0).max(BP_SCALE);
const source = z.enum(["TASK", "MATERIAL", "LEISURE", "NEED", "WAIT"]);
const stake = z.strictObject({
  source,
  id,
  step: id,
  reason: z.enum(["REFUSED", "SUCCESS", "BASELINE"]),
  target: z.strictObject({ kind: z.enum(["PERSON", "OBJECT"]), id }),
  change: z.int().min(-BP_SCALE).max(BP_SCALE),
});
const variant = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("EXPECTED") }),
  z.strictObject({ kind: z.literal("TOLERANCE"), rho: bp }),
  z.strictObject({
    kind: z.literal("ASYMMETRIC"),
    lambda: z
      .int()
      .min(BP_SCALE)
      .max(2 * BP_SCALE),
  }),
]);
const waiting = z.strictObject({
  proposition: positive,
  version: positive,
  loss: z.int().min(-BP_SCALE).negative(),
});
export const riskSchema = z.strictObject({
  formatVersion: z.literal(1),
  resident: id,
  at: id,
  variant,
  waiting: waiting.nullable(),
  stakes: z.array(stake).max(4096),
  intelligence: bp,
  selfConfidence: bp,
  courage: bp,
  impulsivity: bp,
  pressure: bp,
  paralysis: bp,
});
export const lotterySchema = z.strictObject({ key: drawKeySchema, cause: id.max(16777215) });

/** A recorded private scenario. The key and cause belong only to the proposal. */
export type VillageRiskRequest = z.input<typeof riskSchema>;
export type VillageProposalDraw = z.input<typeof lotterySchema>;
export type Policy = z.output<typeof riskSchema>;
export type Row = VillageOutlook["options"][number];
export type Action = Pick<Row, "source" | "id">;
export type Stake = Policy["stakes"][number];
export type Branch = Pick<Stake, "step" | "reason"> & { probability: number; value: number };
export interface WeightedStake extends Pick<Stake, "target" | "change"> {
  weight: number;
  points: number;
}
export interface Balance extends Branch {
  base: number;
  stakes: WeightedStake[];
}
export interface Estimate {
  proposition: number;
  version: number;
  prior: number | null;
  probability: number;
  successes: number;
  attempts: number[];
}

export interface Assessment extends Action {
  reason: string | null;
  estimate: Estimate | null;
  outcomes: Balance[];
  expected: number | null;
  downside: number | null;
  penalty: number | null;
  pressureCost: number;
  utility: number | null;
  group: number | null;
  weight: number;
}

export interface Group {
  members: Action[];
  utility: number;
  baseWeight: number;
  weight: number;
}

interface Panel extends Omit<Policy, "stakes" | "at"> {
  at: Instant;
  until: Instant;
  table: 1;
  temperature: number;
  overflow: number;
  options: Assessment[];
  groups: Group[];
  best: Action;
}

/** Match the two personal views at one cut. Historical examples are read from that resident's copies. */
export interface VillageRiskContext {
  readonly outlook: VillageOutlook;
  readonly values: VillageValues;
  readonly archive: unknown;
}
export type VillageRiskPanel = DeepReadonly<Panel>;

/** A proposal identifies just the first action. Its receipt never resolves a world event. */
export interface VillageActionProposal {
  readonly selected: Action;
  readonly panel: VillageRiskPanel;
  readonly receipt: DrawReceipt;
}

export interface VillageRiskError {
  readonly code: "INVALID_RISK" | "INVALID_VIEW" | "INVALID_DRAW";
}
