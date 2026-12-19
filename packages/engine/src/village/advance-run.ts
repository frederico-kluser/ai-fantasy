/**
 * Advance runner (village.md §3.4 and §8, ADR 0038, TEM-05). The runner jumps
 * from wake to wake: the next wake is the earlier of the first pending agenda
 * entry and the first relevant threshold crossing. Passive counters are
 * integrated exactly to the wake, due agenda events pass through the TEM-03
 * rule and the TEM-04 transaction reducer, and rule-provided counter changes
 * apply after the event. A jump never crosses an event or a threshold; an
 * instant is closed atomically and a failure publishes nothing.
 */
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import type {
  PassiveCounter,
  ThresholdCrossing,
  VillageAdvanceError,
  VillageAdvanceOptions,
  VillageAdvanceOutcome,
  VillageAdvanceRecord,
  VillageAdvanceResult,
  VillageAdvanceState,
  VillageAdvanceWake,
  VillageDecision,
  VillageRule,
  VillageRuleView,
} from "./advance-types.ts";
import { integrateCounters, mergeCounterUpdates } from "./advance-counters.ts";
import { isValidAdvanceInstant, nextWakeOf, normalizeAdvanceState } from "./advance-state.ts";
import { DEFAULT_SCHEDULE_LIMITS } from "./schedule.ts";
import { runInstant } from "./schedule-run.ts";
import type { ScheduleLimits, ScheduleEntry, ScheduleRule } from "./schedule.ts";
import { runTransaction, type TransactionInput, type TransactionOutcome } from "./transactions.ts";

interface StepResult {
  readonly state: VillageAdvanceState;
  readonly crossings: readonly ThresholdCrossing[];
  readonly record: VillageAdvanceRecord | null;
}

interface EventStepInput {
  readonly state: VillageAdvanceState;
  readonly instant: Instant;
  readonly counters: readonly PassiveCounter[];
  readonly crossings: readonly ThresholdCrossing[];
  readonly rule: VillageRule;
  readonly limits: ScheduleLimits;
}

type TransactionEntries = Pick<TransactionInput, "shocks" | "contracts" | "intentions">;

function outcomeIsCausal(outcome: TransactionOutcome): boolean {
  return (
    outcome.issued.length > 0 ||
    outcome.replayed.length > 0 ||
    outcome.effects.length > 0 ||
    outcome.draws.length > 0
  );
}

function recordOf(
  instant: Instant,
  processed: readonly ScheduleEntry[],
  outcome: TransactionOutcome,
  crossings: readonly ThresholdCrossing[],
): VillageAdvanceRecord | null {
  if (processed.length === 0 && crossings.length === 0 && !outcomeIsCausal(outcome)) return null;
  return {
    instant,
    processed,
    issued: outcome.issued,
    replayed: outcome.replayed,
    effects: outcome.effects,
    draws: outcome.draws,
    crossings,
  };
}

function transactionEntries(decisions: readonly VillageDecision[]): TransactionEntries {
  return {
    shocks: decisions.flatMap((decision) => decision.shocks ?? []),
    contracts: decisions.flatMap((decision) => decision.contracts ?? []),
    intentions: decisions.flatMap((decision) => decision.intentions ?? []),
  };
}

function processEvents(input: EventStepInput): Result<StepResult, VillageAdvanceError> {
  const decisions: VillageDecision[] = [];
  const view: VillageRuleView = {
    instant: input.instant,
    transaction: input.state.transaction,
    counters: input.counters,
  };
  const wrapped: ScheduleRule = (entry) => {
    const decision = input.rule(entry, view);
    decisions.push(decision);
    return decision.actions ?? [];
  };
  const run = runInstant(input.state.agenda, input.instant, wrapped, input.limits);
  if (!run.ok) {
    return err({ code: "SCHEDULE_ERROR", instant: input.instant, schedule: run.error });
  }
  const updates = decisions.flatMap((decision) => decision.counters ?? []);
  const merged = mergeCounterUpdates(input.counters, updates, input.instant);
  if (!merged.ok) return err(merged.error);
  const outcome = runTransaction(input.state.transaction, {
    instant: input.instant,
    ...transactionEntries(decisions),
  });
  if (!outcome.ok) {
    return err({ code: "TRANSACTION_ERROR", instant: input.instant, transaction: outcome.error });
  }
  const state: VillageAdvanceState = {
    instant: input.instant,
    transaction: outcome.value.state,
    agenda: run.value.agenda,
    counters: merged.value,
    paused: false,
  };
  return ok({
    state,
    crossings: input.crossings,
    record: recordOf(input.instant, run.value.processed, outcome.value, input.crossings),
  });
}

function closeWithoutEvents(
  state: VillageAdvanceState,
  instant: Instant,
  counters: readonly PassiveCounter[],
  crossings: readonly ThresholdCrossing[],
): Result<StepResult, VillageAdvanceError> {
  const outcome = runTransaction(state.transaction, { instant });
  if (!outcome.ok) {
    return err({ code: "TRANSACTION_ERROR", instant, transaction: outcome.error });
  }
  const nextState: VillageAdvanceState = {
    instant,
    transaction: outcome.value.state,
    agenda: state.agenda,
    counters,
    paused: false,
  };
  return ok({
    state: nextState,
    crossings,
    record: recordOf(instant, [], outcome.value, crossings),
  });
}

function stepAtWake(
  state: VillageAdvanceState,
  wake: VillageAdvanceWake,
  rule: VillageRule,
  limits: ScheduleLimits,
): Result<StepResult, VillageAdvanceError> {
  const integrated = integrateCounters(state.counters, wake.instant - state.instant, wake.instant);
  if (!integrated.ok) return integrated;
  const due = state.agenda.entries.some((entry) => entry.instant === wake.instant);
  if (!due) {
    return closeWithoutEvents(
      state,
      wake.instant,
      integrated.value.counters,
      integrated.value.crossings,
    );
  }
  return processEvents({
    state,
    instant: wake.instant,
    counters: integrated.value.counters,
    crossings: integrated.value.crossings,
    rule,
    limits,
  });
}

function finishAdvance(
  state: VillageAdvanceState,
  target: Instant,
  wake: VillageAdvanceWake | null,
  history: readonly VillageAdvanceRecord[],
): Result<VillageAdvanceResult, VillageAdvanceError> {
  const integrated = integrateCounters(state.counters, target - state.instant, target);
  if (!integrated.ok) return integrated;
  const closed = closeWithoutEvents(
    state,
    target,
    integrated.value.counters,
    integrated.value.crossings,
  );
  if (!closed.ok) return closed;
  const records = closed.value.record === null ? history : [...history, closed.value.record];
  const outcome: VillageAdvanceOutcome =
    wake === null ? { kind: "IDLE", instant: target } : { kind: "REACHED", instant: target };
  return ok({
    state: closed.value.state,
    outcome,
    history: records,
    nextWake: nextWakeOf(closed.value.state),
  });
}

function runAdvance(
  initial: VillageAdvanceState,
  target: Instant,
  rule: VillageRule,
  limits: ScheduleLimits,
): Result<VillageAdvanceResult, VillageAdvanceError> {
  let current = initial;
  const history: VillageAdvanceRecord[] = [];
  for (;;) {
    const wake = nextWakeOf(current);
    if (wake === null || wake.instant > target) {
      return finishAdvance(current, target, wake, history);
    }
    const stepped = stepAtWake(current, wake, rule, limits);
    if (!stepped.ok) return stepped;
    pushRecord(history, stepped.value.record);
    current = stepped.value.state;
    const stopped = stopOutcome(current, wake, target, stepped.value.crossings, history);
    if (stopped !== null) return ok(stopped);
  }
}

function pushRecord(history: VillageAdvanceRecord[], record: VillageAdvanceRecord | null): void {
  if (record !== null) history.push(record);
}

function stopOutcome(
  state: VillageAdvanceState,
  wake: VillageAdvanceWake,
  target: Instant,
  crossings: readonly ThresholdCrossing[],
  history: readonly VillageAdvanceRecord[],
): VillageAdvanceResult | null {
  if (wake.instant === target) {
    return {
      state,
      outcome: { kind: "REACHED", instant: target },
      history,
      nextWake: nextWakeOf(state),
    };
  }
  if (crossings.length === 0) return null;
  return {
    state,
    outcome: { kind: "THRESHOLD", instant: wake.instant, crossings },
    history,
    nextWake: nextWakeOf(state),
  };
}

function pausedResult(state: VillageAdvanceState): VillageAdvanceResult {
  return {
    state,
    outcome: { kind: "PAUSED", instant: state.instant },
    history: [],
    nextWake: nextWakeOf(state),
  };
}

/**
 * Advances the closed state to `target`, which must not precede the closed
 * instant. The target is included: events and thresholds exactly at `target`
 * are closed before returning REACHED. A threshold before the target returns
 * THRESHOLD with the closed state so the caller can react; an operator pause
 * returns PAUSED without moving anything; no pending event or threshold ahead
 * returns IDLE after projecting the counters to the target. A schedule or
 * transaction failure returns the diagnostic and publishes nothing.
 */
export function advanceVillage(
  state: VillageAdvanceState,
  target: Instant,
  rule: VillageRule,
  options: VillageAdvanceOptions = {},
): Result<VillageAdvanceResult, VillageAdvanceError> {
  const normalized = normalizeAdvanceState(state);
  if (!normalized.ok) return normalized;
  if (!isValidAdvanceInstant(target)) return err({ code: "INVALID_INSTANT", target });
  if (target < normalized.value.instant) {
    return err({
      code: "PAST_INSTANT",
      instant: target,
      closedAt: normalized.value.instant,
    });
  }
  if (normalized.value.paused) return ok(pausedResult(normalized.value));
  return runAdvance(
    normalized.value,
    target,
    rule,
    options.scheduleLimits ?? DEFAULT_SCHEDULE_LIMITS,
  );
}
