/**
 * Recording of village log commands (ARQ-02). An advance captures the rule
 * decisions it consumed while executing and the causal history it produced;
 * a pause captures the operator flag without moving the clock. Every record
 * stores the next wake and the canonical hash of its closed state.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { hashState } from "../session/hash.ts";
import type { Instant } from "./calendar.ts";
import {
  setOperatorPause,
  type VillageAdvanceError,
  type VillageAdvanceState,
  type VillageRule,
} from "./advance.ts";
import { nextWakeOf, normalizeAdvanceState } from "./advance-state.ts";
import type {
  VillageCheckpointError,
  VillageCommandCapture,
  VillageLogRecord,
  VillageRecordedDecision,
} from "./checkpoint-types.ts";
import { advanceLoop } from "./checkpoint-replay.ts";

function recordingFailure(instant: Instant, error: VillageAdvanceError): VillageCheckpointError {
  return { code: "RECORDING_FAILED", instant, advance: error };
}

/**
 * Records one advance command: executes the rule from the closed state to
 * the target, resumes threshold wakes, captures every decision the rule gave
 * and the causal history, then hashes the closed state.
 */
export function recordVillageAdvance(
  state: VillageAdvanceState,
  target: Instant,
  rule: VillageRule,
): Result<VillageCommandCapture, VillageCheckpointError> {
  const decisions: VillageRecordedDecision[] = [];
  const recordingRule: VillageRule = (entry, view) => {
    const decision = rule(entry, view);
    decisions.push({ entry, decision });
    return decision;
  };
  const loop = advanceLoop(state, target, recordingRule);
  if (!loop.ok) return err(recordingFailure(target, loop.error));
  const record: VillageLogRecord = {
    command: { kind: "ADVANCE", target },
    decisions,
    outcome: loop.value.outcome,
    history: loop.value.history,
    nextWake: loop.value.nextWake,
    stateHash: hashState(loop.value.state),
  };
  return ok({ state: loop.value.state, record });
}

/** Records one operator pause command without moving the closed state. */
export function recordVillagePause(
  state: VillageAdvanceState,
  paused: boolean,
): Result<VillageCommandCapture, VillageCheckpointError> {
  const normalized = normalizeAdvanceState(state);
  if (!normalized.ok) return err(recordingFailure(state.instant, normalized.error));
  const next = setOperatorPause(normalized.value, paused);
  const record: VillageLogRecord = {
    command: { kind: "PAUSE", paused },
    decisions: [],
    outcome: null,
    history: [],
    nextWake: nextWakeOf(next),
    stateHash: hashState(next),
  };
  return ok({ state: next, record });
}
