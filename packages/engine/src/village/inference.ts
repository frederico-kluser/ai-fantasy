/** Private nested belief inference and the first shared plan probes (MEN-01, ADR 0066). */
import { div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { VillageClaimReview } from "./claims.ts";
import { InferenceBudget } from "./inference-budget.ts";
import { follow, type Perspective } from "./inference-path.ts";
import {
  inferenceSchema,
  MAX_DEPTH,
  type Decision,
  type Probe,
  type InferenceQuery,
  type VillageInferenceContext,
  type VillageInferenceError,
  type VillageInference,
} from "./inference-profile.ts";

export {
  INFERENCE_FORMAT_VERSION,
  type VillageInferenceContext,
  type VillageInferenceRequest,
  type VillageInferenceError,
  type VillageInference,
  type AttributedBelief,
  type InferenceCost,
  type InferenceQuery,
} from "./inference-profile.ts";

function validRequests({ resident, requests }: Decision) {
  const seen = new Set<number>();
  for (const row of requests) {
    if (seen.has(row.id)) return false;
    seen.add(row.id);
    if (row.kind !== "WAIT" && row.path[0] === resident) return false;
  }
  return true;
}

function personal(context: VillageInferenceContext, input: Decision): Perspective | null {
  const { formation, claims } = context;
  const { at, resident, proposition } = input;
  if (formation.resident !== resident || formation.at !== at) return null;
  const result = claims.read({ resident, proposition, at });
  if (!result.ok) return null;
  const view = result.value;
  if (view.resident !== resident || view.cut !== at || view.proposition !== proposition)
    return null;
  return {
    view,
    depthLimit: Math.min(MAX_DEPTH, div(input.intelligence, 2500)),
    readsConflict: input.perceptiveness - div(formation.tracks.trustInOthers.effective, 4) >= 6000,
    confidenceScale: 5000 + div(input.selfConfidence, 2),
    budget: new InferenceBudget(input.limit),
  };
}

function observations({ alternatives, acceptedVersion, reason }: VillageClaimReview) {
  const frequencies = alternatives
    .map(({ version, evidence }) => ({ version, count: evidence.length }))
    .sort((a, b) => a.version - b.version);
  return { acceptedVersion, reason, frequencies };
}

type Projection = Pick<InferenceQuery, "reason" | "estimates" | "responses">;

function unknown(reason: InferenceQuery["reason"]): Projection {
  return { reason, estimates: [], responses: [] };
}

function probe(person: Perspective, row: Probe): Projection {
  const { budget } = person;
  if (row.kind !== "ATTRIBUTE" && !budget.take("plans")) return unknown("BUDGET");
  if (row.kind === "WAIT") return { reason: "COMPLETE", estimates: [], responses: [] };
  const reading = follow(person, row.path);
  if (!reading.ok) return unknown(reading.error);
  const { estimates, story } = reading.value;
  if (row.kind === "ATTRIBUTE") return { reason: "COMPLETE", estimates, responses: [] };
  if (!budget.take("responses")) return unknown("BUDGET");
  const reply = { kind: "REPEAT", version: story.version } as const;
  if (!budget.take("responses")) return unknown("BUDGET");
  return { reason: "COMPLETE", estimates, responses: [reply, { kind: "WITHHOLD", version: null }] };
}

function evaluate(person: Perspective, row: Probe): InferenceQuery {
  const { budget } = person;
  const before = budget.used;
  const result = probe(person, row);
  const discarded = result.reason !== "COMPLETE";
  if (discarded) budget.discard();
  const uncertain = discarded || result.estimates.some((estimate) => estimate.version === null);
  return { id: row.id, kind: row.kind, ...result, uncertain, spent: budget.used - before };
}

/**
 * Ask what others might believe using one observer's own frozen evidence.
 * The root, every proposed action, each response and each consulted mind draw
 * on the same finite budget. Incomplete branches return the observed baseline.
 */
export function inferVillageBeliefs(
  context: VillageInferenceContext,
  raw: unknown,
): Result<VillageInference, VillageInferenceError> {
  const parsed = inferenceSchema.safeParse(raw);
  if (!parsed.success || !validRequests(parsed.data)) return err({ code: "INVALID_INFERENCE" });
  const input = parsed.data;
  const person = personal(context, input);
  if (!person) return err({ code: "INVALID_VIEW" });
  const { formatVersion, resident, at, proposition, requests } = input;
  const queries = requests.sort((a, b) => a.id - b.id).map((row) => evaluate(person, row));
  return ok({
    formatVersion,
    resident,
    at,
    proposition,
    depthLimit: person.depthLimit,
    observed: observations(person.view),
    queries,
    cost: person.budget.snapshot(),
  });
}
