/** Wire document and private results of a bounded forecast (MEN-03, ADR 0075). */
import { z } from "zod";
import type { DeepReadonly } from "../presets/primitives.ts";
import type { Instant } from "./calendar.ts";
import type { VillageGoalAgenda } from "./goals.ts";
import {
  inferenceSchema,
  MAX_DEPTH,
  type AttributedBelief,
  type InferenceCost,
  type InferenceQuery,
  type VillageInferenceContext,
} from "./inference-profile.ts";

const positive = z.uint32().positive();
const points = z.int().min(0).max(10000);
const effect = z.int().min(-10000).max(10000);
const condition = z.strictObject({
  proposition: positive,
  version: positive,
  path: z.array(z.uint32()).max(MAX_DEPTH),
  loss: effect.max(0),
});
export const step = z.strictObject({
  id: positive,
  seconds: positive,
  gain: effect,
  gate: condition.nullable(),
});
const recipe = z.strictObject({
  source: z.enum(["TASK", "MATERIAL", "LEISURE"]),
  id: z.uint32(),
  steps: z.array(step).min(1).max(MAX_DEPTH),
});
export const outcomeSchema = inferenceSchema.omit({ requests: true, proposition: true }).extend({
  stress: points,
  importance: points,
  detail: z.boolean(),
  plans: z.array(recipe).max(64),
});
export type Request = z.output<typeof outcomeSchema>;
export type Recipe = Request["plans"][number];
export type Step = Recipe["steps"][number];
export type Gate = NonNullable<Step["gate"]>;
export type Option = VillageGoalAgenda["options"][number];
export type Stop =
  InferenceQuery["reason"] | "BASELINE" | "INELIGIBLE" | "WIDTH" | "TIME" | "RISK" | "UNCERTAIN";
export type Failure =
  Exclude<Stop, "BASELINE" | "INELIGIBLE" | "WIDTH" | "RISK" | "COMPLETE"> | "INVALID_VIEW";
export interface Limits {
  depth: number;
  width: number;
  limit: number;
}

export interface Expectation {
  step: number;
  proposition: number;
  version: number;
  basis: "FREQUENCY" | "MIND";
  acceptedVersion: number | null;
  probability: number;
  supports: number;
  total: number;
  estimates: readonly AttributedBelief[];
  evidence: readonly { version: number; receivedAt: Instant; reportedBy: number | null }[];
}

export interface Outcome {
  probability: number;
  value: number;
  step: number;
  reason: "SUCCESS" | "REFUSED";
}

export interface Projection {
  expected: number | null;
  stop: Stop;
  expectations: readonly Expectation[];
  outcomes: readonly Outcome[];
}

type Key = Pick<Option, "source" | "id">;
export type Alternative = Option & Projection;
export interface Trace extends Key {
  stop: Stop;
  spent: number;
  deadline: number;
}
export interface Surprise extends Key {
  step: number;
  proposition: number;
  expected: number;
  observed: number;
  at: Instant;
}

interface Forecast {
  formatVersion: 1;
  profile: 1;
  resident: number;
  at: Instant;
  until: Instant;
  limits: Limits;
  baseline: Key & { value: number };
  best: Key & { value: number };
  options: readonly Alternative[];
  cost: InferenceCost;
  errors: readonly Surprise[];
  trace: readonly Trace[];
}

/** A disposable estimate. A recommended first step never commits an action. */
export type VillageOutlook = DeepReadonly<Forecast>;

/** Authenticated views for one resident. A previous private forecast can be checked for surprises. */
export interface VillageOutcomeContext extends VillageInferenceContext {
  readonly agenda: VillageGoalAgenda;
  readonly prior?: VillageOutlook;
}

/** Subjective local recipes, mental profile and search budget for one cut. */
export type VillageOutcomeRequest = z.input<typeof outcomeSchema>;

/** A malformed request or mismatch between the personal views discloses no partial forecast. */
export interface VillageOutcomeError {
  readonly code: "INVALID_OUTCOMES" | "INVALID_VIEW";
}
