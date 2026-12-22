/** VID-05 public operations. A checkpoint contains the decisions' inputs and one state hash. */
import { err } from "../domain/result.ts";
import { hashState } from "../session/hash.ts";
import { openBirthPlan } from "./birth-open.ts";
import { birthSaveSchema, type VillageBirthCheckpoint } from "./birth-schema.ts";
import type { BirthResult, VillageBirthContext, VillageBirthState } from "./birth-types.ts";
import { closeBirths } from "./birth-run.ts";

export type {
  VillageBirthCheckpoint,
  VillageBirthPlan,
  BirthOpportunity,
  BirthLoss,
} from "./birth-schema.ts";
export type * from "./birth-types.ts";

/** Open the plan at the life instant and settle all changes due at that instant. */
export function createVillageBirths(
  context: VillageBirthContext,
  raw: unknown,
): BirthResult<VillageBirthState> {
  const start = openBirthPlan(context, raw);
  return start.ok ? closeBirths(start.value, start.value.life.instant, true) : start;
}

/** Close the interval to target, preserving the previous revision on refusal. */
export function advanceVillageBirths(
  state: VillageBirthState,
  target: number,
): BirthResult<VillageBirthState> {
  return closeBirths(state, target);
}

/** Save only validated inputs and the expected state hash of a completed cut. */
export function checkpointVillageBirths(state: VillageBirthState): VillageBirthCheckpoint {
  return {
    formatVersion: 1,
    profile: 1,
    at: state.life.instant,
    plan: state.plan,
    hash: hashState(state),
  };
}

/** Rebuild the exact cut from the same opening. Reject changed or incompatible data. */
export function restoreVillageBirths(
  context: VillageBirthContext,
  raw: unknown,
): BirthResult<VillageBirthState> {
  const saved = birthSaveSchema.safeParse(raw);
  if (!saved.success) return err({ code: "INVALID_BIRTH_CHECKPOINT" });
  const initial = createVillageBirths(context, saved.data.plan);
  if (!initial.ok) return initial;
  const restored = advanceVillageBirths(initial.value, saved.data.at);
  if (!restored.ok || hashState(restored.value) !== saved.data.hash)
    return err({ code: "INVALID_BIRTH_CHECKPOINT" });
  return restored;
}
