/**
 * Synthetic states, rules and unwrap helpers for the village advance tests
 * (TEM-05). Every value is synthetic; no clock, randomness, network or model
 * is used. The helpers keep the test bodies free of logic (D-32).
 */
import type { Result } from "../../src/domain/result.ts";
import { SECONDS_PER_DAY } from "../../src/village/calendar.ts";
import {
  advanceVillage,
  createPassiveCounter,
  createVillageAdvanceState,
  type PassiveCounter,
  type PassiveCounterId,
  type PassiveThreshold,
  type PassiveThresholdDirection,
  type VillageAdvanceError,
  type VillageAdvanceOptions,
  type VillageAdvanceOutcome,
  type VillageAdvanceRecord,
  type VillageAdvanceResult,
  type VillageAdvanceState,
  type VillageAdvanceWake,
  type VillageDecision,
  type VillageRule,
} from "../../src/village/advance.ts";
import {
  emptyAgenda,
  type ScheduleAgenda,
  type SchedulePhase,
} from "../../src/village/schedule.ts";
import type {
  TransactionContract,
  TransactionShock,
  TransactionState,
} from "../../src/village/transactions.ts";
import { instant } from "./village.ts";
import {
  balance,
  contract,
  error,
  shock,
  transactionState,
  value,
} from "./village-transactions.ts";
import { schedule } from "./village-schedule.ts";

/** One civil year of 365 days in seconds. */
export const YEAR_SECONDS = 365 * SECONDS_PER_DAY;

/** One day in seconds. */
export const DAY_SECONDS = SECONDS_PER_DAY;

/** Fixture counter id; the brand is earned by the small validated integer. */
export function counterId(value: number): PassiveCounterId {
  return value as PassiveCounterId;
}

/** A threshold at a level and direction of crossing. */
export function threshold(
  level: number,
  direction: PassiveThresholdDirection = "RISE",
): PassiveThreshold {
  return { level, direction };
}

export interface CounterOptions {
  readonly id?: number;
  readonly level?: number;
  readonly remainder?: number;
  readonly rate?: number;
  readonly scale?: number;
  readonly min?: number;
  readonly max?: number;
  readonly thresholds?: readonly PassiveThreshold[];
}

/** Builds one validated passive counter; absent fields use neutral values. */
export function counter(options: CounterOptions = {}): PassiveCounter {
  return value(
    createPassiveCounter({
      id: counterId(options.id ?? 1),
      level: options.level ?? 0,
      remainder: options.remainder ?? 0,
      rate: options.rate ?? 0,
      scale: options.scale ?? 1,
      min: options.min ?? 0,
      max: options.max ?? 1_000_000,
      thresholds: options.thresholds ?? [],
    }),
  );
}

export interface EventSpec {
  readonly eventId: number;
  readonly at: number;
  readonly phase: SchedulePhase;
}

/** Builds an agenda with the given events, in the given insertion order. */
export function scheduledAgenda(specs: readonly EventSpec[]): ScheduleAgenda {
  return specs.reduce(
    (agenda, spec) => schedule(agenda, spec.eventId, spec.at, spec.phase).agenda,
    emptyAgenda(),
  );
}

export interface AdvanceStateOptions {
  readonly instant?: number;
  readonly transaction?: TransactionState;
  readonly agenda?: ScheduleAgenda;
  readonly counters?: readonly PassiveCounter[];
  readonly paused?: boolean;
}

/** Builds a validated advance state; the transaction opens with two accounts. */
export function advanceState(options: AdvanceStateOptions = {}): VillageAdvanceState {
  const at = options.instant ?? 0;
  return value(
    createVillageAdvanceState({
      instant: instant(at),
      transaction:
        options.transaction ??
        transactionState({ instant: at, balances: [balance(1, 20), balance(2, 0)] }),
      agenda: options.agenda ?? emptyAgenda(),
      counters: options.counters ?? [],
      paused: options.paused ?? false,
    }),
  );
}

/** The rule that makes no decision. */
export function noDecisions(): VillageDecision {
  return {};
}

/** The rule value of `noDecisions`, for calls that take a rule. */
export const NO_DECISIONS: VillageRule = noDecisions;

export interface EventDecision {
  readonly eventId: number;
  readonly decision: VillageDecision;
}

/** A rule that answers by explicit event id and returns no decision otherwise. */
export function eventRule(specs: readonly EventDecision[]): VillageRule {
  return (entry) => specs.find((spec) => spec.eventId === entry.eventId)?.decision ?? {};
}

export function advanceAt(
  state: VillageAdvanceState,
  target: number,
  rule: VillageRule,
  options: VillageAdvanceOptions = {},
): Result<VillageAdvanceResult, VillageAdvanceError> {
  return advanceVillage(state, instant(target), rule, options);
}

export function advanceOk(
  state: VillageAdvanceState,
  target: number,
  rule: VillageRule,
  options: VillageAdvanceOptions = {},
): VillageAdvanceResult {
  return value(advanceAt(state, target, rule, options));
}

export function advanceError(
  state: VillageAdvanceState,
  target: number,
  rule: VillageRule,
  options: VillageAdvanceOptions = {},
): VillageAdvanceError {
  return error(advanceAt(state, target, rule, options));
}

/** A completed run: the final closed state, its outcome and concatenated history. */
export interface AdvanceRun {
  readonly state: VillageAdvanceState;
  readonly outcome: VillageAdvanceOutcome;
  readonly history: readonly VillageAdvanceRecord[];
  readonly nextWake: VillageAdvanceWake | null;
}

/** Advances to a target, resuming at threshold wakes without changing the plan. */
export function runTo(
  state: VillageAdvanceState,
  target: number,
  rule: VillageRule,
  options: VillageAdvanceOptions = {},
): AdvanceRun {
  let current = state;
  let history: VillageAdvanceRecord[] = [];
  let result = advanceOk(current, target, rule, options);
  while (result.outcome.kind === "THRESHOLD") {
    history = [...history, ...result.history];
    current = result.state;
    result = advanceOk(current, target, rule, options);
  }
  return {
    state: result.state,
    outcome: result.outcome,
    history: [...history, ...result.history],
    nextWake: result.nextWake,
  };
}

/** Advances through partition targets in order and concatenates the history. */
export function runPartitioned(
  state: VillageAdvanceState,
  targets: readonly number[],
  rule: VillageRule,
  options: VillageAdvanceOptions = {},
): AdvanceRun {
  let current = state;
  let history: VillageAdvanceRecord[] = [];
  let last: AdvanceRun | null = null;
  for (const target of targets) {
    const run = runTo(current, target, rule, options);
    history = [...history, ...run.history];
    current = run.state;
    last = run;
  }
  if (last === null) throw new RangeError("a partitioned run needs at least one target");
  return { state: last.state, outcome: last.outcome, history, nextWake: last.nextWake };
}

export interface DayScenario {
  readonly initial: VillageAdvanceState;
  readonly rule: VillageRule;
  readonly single: AdvanceRun;
  readonly quarters: AdvanceRun;
}

/** One day with salaries, contracts, a future event and a passive counter. */
export function dayScenario(): DayScenario {
  const rule = eventRule([
    { eventId: 10, decision: { shocks: [shock(10, 1, 9)] } },
    { eventId: 11, decision: { contracts: [contract(11, 1, 2, 7)] } },
    { eventId: 12, decision: { contracts: [contract(12, 1, 2, 2)] } },
    { eventId: 13, decision: { contracts: [contract(13, 1, 2, 1)] } },
    { eventId: 14, decision: { contracts: [contract(14, 1, 2, 1)] } },
  ]);
  const initial = advanceState({
    instant: 0,
    transaction: transactionState({ instant: 0, balances: [balance(1, 20), balance(2, 0)] }),
    agenda: scheduledAgenda([
      { eventId: 10, at: 21_600, phase: "APPLY_SHOCKS" },
      { eventId: 11, at: 43_200, phase: "SETTLE_TRANSFERS" },
      { eventId: 12, at: 86_399, phase: "SETTLE_TRANSFERS" },
      { eventId: 13, at: 86_400, phase: "SETTLE_TRANSFERS" },
      { eventId: 14, at: 86_401, phase: "SETTLE_TRANSFERS" },
    ]),
    counters: [counter({ id: 1, level: 5, remainder: 2, scale: 7, rate: 3, max: 100_000 })],
  });
  return {
    initial,
    rule,
    single: runTo(initial, DAY_SECONDS, rule),
    quarters: runPartitioned(initial, [21_600, 43_200, 64_800, DAY_SECONDS], rule),
  };
}

export interface CutScenario {
  readonly initial: VillageAdvanceState;
  readonly rule: VillageRule;
  readonly atLimit: AdvanceRun;
  readonly afterTransfer: AdvanceRun;
}

/** A charge due exactly at `cut` and a future transfer at `cut + 1`. */
export function cutScenario(cut: number): CutScenario {
  const rule = eventRule([
    { eventId: 1, decision: { contracts: [contract(1, 1, 2, 7)] } },
    { eventId: 2, decision: { contracts: [contract(2, 1, 2, 5)] } },
  ]);
  const initial = advanceState({
    instant: 0,
    transaction: transactionState({ instant: 0, balances: [balance(1, 20), balance(2, 0)] }),
    agenda: scheduledAgenda([
      { eventId: 1, at: cut, phase: "SETTLE_TRANSFERS" },
      { eventId: 2, at: cut + 1, phase: "SETTLE_TRANSFERS" },
    ]),
  });
  const atLimit = runTo(initial, cut, rule);
  return { initial, rule, atLimit, afterTransfer: runTo(atLimit.state, cut + 1, rule) };
}

/** Initial state of three simultaneous events at the second 100. */
export function simultaneousInitial(): VillageAdvanceState {
  return advanceState({
    instant: 0,
    transaction: transactionState({ instant: 0, balances: [balance(1, 5), balance(2, 0)] }),
    agenda: scheduledAgenda([
      { eventId: 1, at: 100, phase: "APPLY_SHOCKS" },
      { eventId: 2, at: 100, phase: "APPLY_SHOCKS" },
      { eventId: 3, at: 100, phase: "SETTLE_TRANSFERS" },
    ]),
  });
}

/** The rule whose second shock would make the balance negative. */
export function simultaneousFailingRule(): VillageRule {
  return eventRule([
    { eventId: 1, decision: { shocks: [shock(1, 1, 2)] } },
    { eventId: 2, decision: { shocks: [shock(2, 1, -100)] } },
    { eventId: 3, decision: { contracts: [contract(3, 1, 2, 3)] } },
  ]);
}

/** The same simultaneous events with a shock the balance can settle. */
export function simultaneousValidRule(): VillageRule {
  return eventRule([
    { eventId: 1, decision: { shocks: [shock(1, 1, 2)] } },
    { eventId: 2, decision: { shocks: [shock(2, 1, -1)] } },
    { eventId: 3, decision: { contracts: [contract(3, 1, 2, 3)] } },
  ]);
}

/** A rule that changes one counter's rate at the event, keeping its level. */
export function counterRateRule(id: number, rate: number): VillageRule {
  return (_entry, view) => {
    const current = view.counters.find((item) => item.id === counterId(id));
    return current === undefined ? {} : { counters: [{ ...current, rate }] };
  };
}

/** Rules and shocks typed for callers that build their own event decisions. */
export type AdvanceShock = TransactionShock;
export type AdvanceContract = TransactionContract;
