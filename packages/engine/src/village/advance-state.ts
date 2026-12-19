/**
 * Closed state of the village advance (village.md §3.4 and §8, ADR 0038,
 * TEM-05). The state keeps the last closed instant, the transaction state and
 * agenda closed there, the passive counters and the operator pause. Creation
 * and every advance validate and canonicalize the state; nothing is mutated.
 */
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import type {
  VillageAdvanceError,
  VillageAdvanceFoundation,
  VillageAdvanceState,
  VillageAdvanceWake,
} from "./advance-types.ts";
import { nextThresholdWake, normalizeCounters } from "./advance-counters.ts";
import { TRANSACTION_INT_MAX } from "./transaction-types.ts";

/** Whether a value can be an advance instant of the transaction profile (u32). */
export function isValidAdvanceInstant(value: number): value is Instant {
  return Number.isSafeInteger(value) && value >= 0 && value <= TRANSACTION_INT_MAX;
}

function stateFieldsProblem(state: VillageAdvanceState): VillageAdvanceError | null {
  if (!isValidAdvanceInstant(state.instant)) {
    return { code: "INVALID_INSTANT", instant: state.instant };
  }
  if (state.transaction.instant !== state.instant) {
    return { code: "INVALID_STATE", field: "transaction", instant: state.instant };
  }
  if (typeof state.paused !== "boolean") {
    return { code: "INVALID_STATE", field: "paused", instant: state.instant };
  }
  const pending = state.agenda.entries.find((entry) => entry.instant <= state.instant);
  if (pending !== undefined) {
    return {
      code: "INVALID_STATE",
      field: "agenda",
      instant: pending.instant,
      eventId: pending.eventId,
    };
  }
  return null;
}

/** Validates a state and returns its canonical copy (counters sorted by id). */
export function normalizeAdvanceState(
  state: VillageAdvanceState,
): Result<VillageAdvanceState, VillageAdvanceError> {
  const problem = stateFieldsProblem(state);
  if (problem !== null) return err(problem);
  const counters = normalizeCounters(state.counters);
  if (!counters.ok) return counters;
  return ok({
    instant: state.instant,
    transaction: state.transaction,
    agenda: state.agenda,
    counters: counters.value,
    paused: state.paused,
  });
}

/**
 * Opens the advance state of a campaign from its closed transaction, agenda
 * and counters. The transaction must be closed at the same instant, and every
 * pending agenda entry must be after it.
 */
export function createVillageAdvanceState(
  foundation: VillageAdvanceFoundation,
): Result<VillageAdvanceState, VillageAdvanceError> {
  return normalizeAdvanceState({
    instant: foundation.instant,
    transaction: foundation.transaction,
    agenda: foundation.agenda,
    counters: foundation.counters ?? [],
    paused: foundation.paused ?? false,
  });
}

/** Publishes the operator pause between closed instants without moving the world. */
export function setOperatorPause(state: VillageAdvanceState, paused: boolean): VillageAdvanceState {
  return { ...state, paused };
}

/**
 * The next wake of a closed state: the earliest pending agenda entry and the
 * earliest threshold crossing, both when they fall at the same instant. With
 * none, the advance has no event or threshold ahead.
 */
export function nextWakeOf(state: VillageAdvanceState): VillageAdvanceWake | null {
  const entry = state.agenda.entries[0] ?? null;
  const threshold = nextThresholdWake(state.counters, state.instant);
  if (entry === null && threshold === null) return null;
  if (entry !== null && (threshold === null || entry.instant <= threshold.instant)) {
    return {
      instant: entry.instant,
      entry,
      counterIds:
        threshold !== null && threshold.instant === entry.instant ? threshold.counterIds : [],
    };
  }
  if (threshold === null) return null;
  return { instant: threshold.instant, entry: null, counterIds: threshold.counterIds };
}
