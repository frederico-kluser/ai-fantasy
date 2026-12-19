/**
 * Independent short-step reference for the TEM-05 advance comparison: walks
 * every second, carries the counter remainder, detects threshold crossings by
 * the side of the scaled level before and after the second and drives the
 * agenda and transaction reducer only on the seconds where they are due. It
 * shares only the public engine API with the jump runner.
 */
import {
  createPassiveCounter,
  runInstant,
  runTransaction,
  toInstant,
  type Instant,
  type PassiveCounter,
  type Result,
  type ScheduleEntry,
  type ScheduleRule,
  type ThresholdCrossing,
  type TransactionInput,
  type TransactionOutcome,
  type VillageAdvanceRecord,
  type VillageAdvanceState,
  type VillageDecision,
  type VillageRule,
  type VillageRuleView,
} from "@ai-fantasy/engine";

export function must<T, E>(result: Result<T, E>): T {
  if (!result.ok) throw new Error(`engine failure: ${JSON.stringify(result.error)}`);
  return result.value;
}

export function at(seconds: number): Instant {
  return must(toInstant(seconds));
}

function stepCounterOnce(counter: PassiveCounter): PassiveCounter {
  const z = counter.scale * counter.level + counter.remainder + counter.rate;
  const minZ = counter.scale * counter.min;
  const maxZ = counter.scale * counter.max;
  const clamped = Math.min(maxZ, Math.max(minZ, z));
  const level = Math.floor(clamped / counter.scale);
  return { ...counter, level, remainder: clamped - level * counter.scale };
}

function crossedThreshold(
  counter: PassiveCounter,
  startZ: number,
  endZ: number,
  threshold: PassiveCounter["thresholds"][number],
): boolean {
  const local = counter.scale * threshold.level;
  if (threshold.direction === "RISE") return startZ < local && endZ >= local;
  const boundary = local + counter.scale - 1;
  return startZ > boundary && endZ <= boundary;
}

function crossingsFor(
  counter: PassiveCounter,
  startZ: number,
  endZ: number,
): readonly ThresholdCrossing[] {
  const crossings: ThresholdCrossing[] = [];
  for (const threshold of counter.thresholds) {
    if (crossedThreshold(counter, startZ, endZ, threshold)) {
      crossings.push({
        counterId: counter.id,
        level: threshold.level,
        direction: threshold.direction,
      });
    }
  }
  return crossings;
}

function crossingsOf(
  before: readonly PassiveCounter[],
  after: readonly PassiveCounter[],
): readonly ThresholdCrossing[] {
  const crossings: ThresholdCrossing[] = [];
  for (const [index, counter] of before.entries()) {
    const stepped = after[index];
    if (stepped === undefined) continue;
    const startZ = counter.scale * counter.level + counter.remainder;
    const endZ = stepped.scale * stepped.level + stepped.remainder;
    crossings.push(...crossingsFor(counter, startZ, endZ));
  }
  return crossings;
}

function mergeCounters(
  current: readonly PassiveCounter[],
  updates: readonly PassiveCounter[],
): readonly PassiveCounter[] {
  let merged = [...current];
  for (const update of updates) {
    const normalized = must(createPassiveCounter(update));
    const known = merged.some((item) => item.id === normalized.id);
    merged = known
      ? merged.map((item) => (item.id === normalized.id ? normalized : item))
      : [...merged, normalized];
  }
  return merged.sort((first, second) => first.id - second.id);
}

type TransactionEntries = Pick<TransactionInput, "shocks" | "contracts" | "intentions">;

function entriesOf(decisions: readonly VillageDecision[]): TransactionEntries {
  return {
    shocks: decisions.flatMap((decision) => decision.shocks ?? []),
    contracts: decisions.flatMap((decision) => decision.contracts ?? []),
    intentions: decisions.flatMap((decision) => decision.intentions ?? []),
  };
}

function causalOutcome(outcome: TransactionOutcome): boolean {
  return (
    outcome.issued.length > 0 ||
    outcome.replayed.length > 0 ||
    outcome.effects.length > 0 ||
    outcome.draws.length > 0
  );
}

function recordOf(
  second: number,
  processed: readonly ScheduleEntry[],
  outcome: TransactionOutcome,
  crossings: readonly ThresholdCrossing[],
): VillageAdvanceRecord | null {
  if (processed.length === 0 && crossings.length === 0 && !causalOutcome(outcome)) return null;
  return {
    instant: at(second),
    processed,
    issued: outcome.issued,
    replayed: outcome.replayed,
    effects: outcome.effects,
    draws: outcome.draws,
    crossings,
  };
}

interface ShortStep {
  readonly state: VillageAdvanceState;
  readonly record: VillageAdvanceRecord | null;
}

function eventSecond(
  state: VillageAdvanceState,
  second: number,
  counters: readonly PassiveCounter[],
  crossings: readonly ThresholdCrossing[],
  rule: VillageRule,
): ShortStep {
  const view: VillageRuleView = { instant: at(second), transaction: state.transaction, counters };
  const decisions: VillageDecision[] = [];
  const wrapped: ScheduleRule = (entry) => {
    const decision = rule(entry, view);
    decisions.push(decision);
    return decision.actions ?? [];
  };
  const run = must(runInstant(state.agenda, at(second), wrapped));
  const merged = mergeCounters(
    counters,
    decisions.flatMap((decision) => decision.counters ?? []),
  );
  const outcome = must(
    runTransaction(state.transaction, { instant: at(second), ...entriesOf(decisions) }),
  );
  return {
    state: {
      instant: at(second),
      transaction: outcome.state,
      agenda: run.agenda,
      counters: merged,
      paused: false,
    },
    record: recordOf(second, run.processed, outcome, crossings),
  };
}

function quietSecond(
  state: VillageAdvanceState,
  second: number,
  target: number,
  counters: readonly PassiveCounter[],
  crossings: readonly ThresholdCrossing[],
): ShortStep {
  if (crossings.length === 0 && second !== target) {
    return { state: { ...state, instant: at(second), counters, paused: false }, record: null };
  }
  const outcome = must(runTransaction(state.transaction, { instant: at(second) }));
  return {
    state: {
      instant: at(second),
      transaction: outcome.state,
      agenda: state.agenda,
      counters,
      paused: false,
    },
    record: recordOf(second, [], outcome, crossings),
  };
}

function shortStepOnce(
  state: VillageAdvanceState,
  second: number,
  target: number,
  rule: VillageRule,
): ShortStep {
  const counters = state.counters.map(stepCounterOnce);
  const crossings = crossingsOf(state.counters, counters);
  if (state.agenda.entries.some((entry) => entry.instant === second)) {
    return eventSecond(state, second, counters, crossings, rule);
  }
  return quietSecond(state, second, target, counters, crossings);
}

export interface ShortStepRun {
  readonly state: VillageAdvanceState;
  readonly history: readonly VillageAdvanceRecord[];
  readonly nextWake: null;
  readonly outcome: null;
  readonly advances: number;
}

/** Runs the scenario one second at a time; `advances` counts the second steps. */
export function shortStepRun(
  initial: VillageAdvanceState,
  target: number,
  rule: VillageRule,
): ShortStepRun {
  let state = initial;
  const history: VillageAdvanceRecord[] = [];
  let advances = 0;
  for (let second = initial.instant + 1; second <= target; second += 1) {
    const step = shortStepOnce(state, second, target, rule);
    if (step.record !== null) history.push(step.record);
    state = step.state;
    advances += 1;
  }
  return { state, history, nextWake: null, outcome: null, advances };
}
