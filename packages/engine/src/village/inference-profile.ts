/** One bounded decision over a private PSI-02 read at the PSI-04 formation cut. */
import { z } from "zod";

import { BP_SCALE } from "../domain/math.ts";
import type { Instant } from "./calendar.ts";
import type { VillageClaimIndex, VillageClaimReview } from "./claims.ts";
import type { VillageFormation } from "./formation.ts";
import { instantSchema } from "./schema.ts";

/** Version of this private, disposable belief and planning projection. */
export const INFERENCE_FORMAT_VERSION = 1;
export const MAX_DEPTH = 3;
const NODE_LIMIT = 64;
const id = z
  .int()
  .nonnegative()
  .transform((n) => n + 0);
const ability = z.int().min(0).max(BP_SCALE);
const path = z.array(id).min(1).max(MAX_DEPTH);
const query = z.discriminatedUnion("kind", [
  z.strictObject({ id, kind: z.literal("ATTRIBUTE"), path }),
  z.strictObject({ id, kind: z.literal("ASK"), path }),
  z.strictObject({ id, kind: z.literal("WAIT") }),
]);

export const inferenceSchema = z.strictObject({
  formatVersion: z.literal(INFERENCE_FORMAT_VERSION),
  resident: id,
  at: instantSchema.refine((at) => at >= 0),
  proposition: z.int().positive(),
  perceptiveness: ability,
  intelligence: ability,
  selfConfidence: ability,
  limit: z.int().min(1).max(NODE_LIMIT),
  requests: z.array(query).min(1).max(NODE_LIMIT),
});

/** A resident's profile, a question and a stable priority key for each alternative. */
export type VillageInferenceRequest = z.input<typeof inferenceSchema>;
export type Decision = z.output<typeof inferenceSchema>;
export type Probe = Decision["requests"][number];

/** Only the owner of the formation may ask the scoped claim reader for a view. */
export interface VillageInferenceContext {
  readonly claims: Pick<VillageClaimIndex, "read">;
  readonly formation: VillageFormation;
}

/** The declared certainty of a hypothesis is separate from its accuracy. */
export interface AttributedBelief {
  readonly subject: number;
  readonly depth: number;
  readonly basis: "STATED" | "POSSIBLE_BLUFF" | "EXPECTED_LISTENER" | "CITED_SOURCE";
  readonly version: number | null;
  readonly confidence: number;
}

/** Any incomplete alternative is discarded, including previously imagined answers. */
export interface InferenceQuery {
  readonly id: number;
  readonly kind: Probe["kind"];
  readonly reason: "COMPLETE" | "NO_CUE" | "AMBIGUOUS" | "DEPTH" | "BUDGET" | "CYCLE";
  readonly uncertain: boolean;
  readonly spent: number;
  readonly estimates: readonly AttributedBelief[];
  readonly responses: readonly {
    readonly kind: "REPEAT" | "WITHHOLD";
    readonly version: number | null;
  }[];
}

/** The root costs one node. Spent nodes are never refunded by a discard. */
export interface InferenceCost {
  readonly limit: number;
  readonly used: number;
  readonly remaining: number;
  readonly beliefs: number;
  readonly plans: number;
  readonly responses: number;
  readonly discarded: number;
}

/** Retained observation and disposable alternatives for one resident and question. */
export interface VillageInference {
  readonly formatVersion: 1;
  readonly resident: number;
  readonly at: Instant;
  readonly proposition: number;
  readonly depthLimit: number;
  readonly observed: {
    readonly acceptedVersion: number | null;
    readonly reason: VillageClaimReview["reason"];
    readonly frequencies: readonly { readonly version: number; readonly count: number }[];
  };
  readonly queries: readonly InferenceQuery[];
  readonly cost: InferenceCost;
}

/** Refusals never identify unsupported third parties. */
export interface VillageInferenceError {
  readonly code: "INVALID_INFERENCE" | "INVALID_VIEW";
}
