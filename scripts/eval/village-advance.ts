/**
 * Deterministic one-month scenario for TEM-05: one advance, four cuts per
 * day, the odd cuts 7/43,200/86,399/86,400 and an independent short-step
 * reference that walks every second. The scenario has daily meals, salaries
 * and charges, a passive counter with a threshold and a second counter that
 * tests the division remainder. The comparison uses only counts, integers
 * and the engine's canonical state hash; it never reads a clock.
 */
import { isDeepStrictEqual } from "node:util";

import {
  SECONDS_PER_DAY,
  advanceVillage,
  createPassiveCounter,
  createTransactionState,
  createVillageAdvanceState,
  emptyAgenda,
  hashState,
  scheduleEvent,
  type AccountId,
  type OperationId,
  type PassiveCounter,
  type PassiveCounterId,
  type ScheduleAgenda,
  type ScheduleEntry,
  type SchedulePhase,
  type TransactionShock,
  type VillageAdvanceOutcome,
  type VillageAdvanceRecord,
  type VillageAdvanceState,
  type VillageAdvanceWake,
  type VillageDecision,
  type VillageFactId,
  type VillageRule,
  type VillageRuleView,
} from "@ai-fantasy/engine";
import { at, must, shortStepRun } from "./village-advance-reference.ts";

const MONTH_DAYS = 30;
const DAY_SECONDS = SECONDS_PER_DAY;
const MONTH_SECONDS = MONTH_DAYS * DAY_SECONDS;
const MEAL_EVENT = 1;
const SALARY_EVENT = 2;
const CHARGE_EVENT = 3;
const EVENT_FACTOR = 10;
const HUNGER_ID = 1;
const TOOLS_ID = 2;
const HUNGER_START = 5000;
const HUNGER_MAX = 20_000;
const HUNGER_THRESHOLD = 7500;
const MEAL_REDUCTION = 1200;
const SALARY_AMOUNT = 9;
const CHARGE_AMOUNT = 7;
const HUNGER_SCALE = 60;
const TOOLS_SCALE = 7;

function factOf(value: number): VillageFactId {
  return value as VillageFactId;
}

function accountOf(value: number): AccountId {
  return value as AccountId;
}

function operationOf(value: number): OperationId {
  return value as OperationId;
}

function counterIdOf(value: number): PassiveCounterId {
  return value as PassiveCounterId;
}

function eventIdOf(day: number, kind: number): VillageFactId {
  return factOf(day * EVENT_FACTOR + kind);
}

function addEvent(
  agenda: ScheduleAgenda,
  eventId: VillageFactId,
  second: number,
  phase: SchedulePhase,
): ScheduleAgenda {
  return must(scheduleEvent(agenda, { eventId, instant: at(second), phase })).agenda;
}

function buildMonthAgenda(): ScheduleAgenda {
  let agenda = emptyAgenda();
  for (let day = 1; day <= MONTH_DAYS; day += 1) {
    const start = (day - 1) * DAY_SECONDS;
    agenda = addEvent(agenda, eventIdOf(day, MEAL_EVENT), start + 43_200, "APPLY_SHOCKS");
    agenda = addEvent(agenda, eventIdOf(day, SALARY_EVENT), start + 86_399, "APPLY_SHOCKS");
    agenda = addEvent(agenda, eventIdOf(day, CHARGE_EVENT), start + 86_399, "SETTLE_TRANSFERS");
  }
  return agenda;
}

function monthCounters(): readonly PassiveCounter[] {
  return [
    must(
      createPassiveCounter({
        id: counterIdOf(HUNGER_ID),
        level: HUNGER_START,
        remainder: 7,
        rate: 1,
        scale: HUNGER_SCALE,
        min: 0,
        max: HUNGER_MAX,
        thresholds: [{ level: HUNGER_THRESHOLD, direction: "RISE" }],
      }),
    ),
    must(
      createPassiveCounter({
        id: counterIdOf(TOOLS_ID),
        level: 7,
        remainder: 2,
        rate: 3,
        scale: TOOLS_SCALE,
        min: 0,
        max: 10_000_000,
        thresholds: [],
      }),
    ),
  ];
}

function monthState(): VillageAdvanceState {
  const transaction = must(
    createTransactionState({
      instant: at(0),
      drawKey: { low: 1, high: 2 },
      balances: [],
      resources: [],
    }),
  );
  return must(
    createVillageAdvanceState({
      instant: at(0),
      transaction,
      agenda: buildMonthAgenda(),
      counters: monthCounters(),
      paused: false,
    }),
  );
}

function mealDecision(view: VillageRuleView): VillageDecision {
  const hunger = view.counters.find((item) => item.id === counterIdOf(HUNGER_ID));
  if (hunger === undefined) return {};
  return {
    counters: [{ ...hunger, level: Math.max(hunger.min, hunger.level - MEAL_REDUCTION) }],
  };
}

function salaryShock(entry: ScheduleEntry): TransactionShock {
  return {
    operationId: operationOf(entry.eventId),
    account: accountOf(1),
    delta: SALARY_AMOUNT,
    cause: null,
  };
}

function chargeContract(entry: ScheduleEntry) {
  return {
    operationId: operationOf(entry.eventId),
    debtor: accountOf(1),
    creditor: accountOf(2),
    amount: CHARGE_AMOUNT,
    cause: null,
  };
}

const monthRule: VillageRule = (entry, view) => {
  const kind = (entry.eventId as number) % EVENT_FACTOR;
  if (kind === MEAL_EVENT) return mealDecision(view);
  if (kind === SALARY_EVENT) return { shocks: [salaryShock(entry)] };
  if (kind === CHARGE_EVENT) return { contracts: [chargeContract(entry)] };
  return {};
};

export interface MonthRun {
  readonly state: VillageAdvanceState;
  readonly history: readonly VillageAdvanceRecord[];
  readonly nextWake: VillageAdvanceWake | null;
  readonly outcome: VillageAdvanceOutcome | null;
  readonly advances: number;
}

/** Advances to one target, resuming at threshold wakes without changing the plan. */
function advanceTo(state: VillageAdvanceState, target: number, rule: VillageRule): MonthRun {
  let current = state;
  let history: VillageAdvanceRecord[] = [];
  let advances = 0;
  let result = must(advanceVillage(current, at(target), rule));
  advances += 1;
  while (result.outcome.kind === "THRESHOLD") {
    history = [...history, ...result.history];
    current = result.state;
    result = must(advanceVillage(current, at(target), rule));
    advances += 1;
  }
  return {
    state: result.state,
    history: [...history, ...result.history],
    nextWake: result.nextWake,
    outcome: result.outcome,
    advances,
  };
}

/** Advances through the partition targets in order and joins the histories. */
function advancePartitioned(
  state: VillageAdvanceState,
  targets: readonly number[],
  rule: VillageRule,
): MonthRun {
  let current = state;
  let history: VillageAdvanceRecord[] = [];
  let advances = 0;
  let outcome: VillageAdvanceOutcome | null = null;
  let nextWake: VillageAdvanceWake | null = null;
  for (const target of targets) {
    const run = advanceTo(current, target, rule);
    current = run.state;
    history = [...history, ...run.history];
    advances += run.advances;
    outcome = run.outcome;
    nextWake = run.nextWake;
  }
  return { state: current, history, nextWake, outcome, advances };
}

function compareRows(first: MonthRun, second: MonthRun): boolean {
  return (
    isDeepStrictEqual(first.state, second.state) &&
    isDeepStrictEqual(first.history, second.history) &&
    isDeepStrictEqual(first.nextWake, second.nextWake)
  );
}

function dailyTargets(offsets: readonly number[]): readonly number[] {
  const targets: number[] = [];
  for (let day = 1; day <= MONTH_DAYS; day += 1) {
    const start = (day - 1) * DAY_SECONDS;
    for (const offset of offsets) targets.push(start + offset);
  }
  return targets;
}

function quarterTargets(): readonly number[] {
  return dailyTargets([21_600, 43_200, 64_800, DAY_SECONDS]);
}

function oddCutTargets(): readonly number[] {
  return dailyTargets([7, 43_200, 86_399, 86_400]);
}

function sumOf(
  history: readonly VillageAdvanceRecord[],
  size: (record: VillageAdvanceRecord) => number,
): number {
  return history.reduce((total, record) => total + size(record), 0);
}

function countersOf(state: VillageAdvanceState, id: PassiveCounterId): PassiveCounter {
  const found = state.counters.find((counter) => counter.id === id);
  if (found === undefined) throw new Error(`missing counter ${String(id)}`);
  return found;
}

export interface ScenarioRow {
  readonly name: string;
  readonly advances: number;
  readonly records: number;
  readonly processed: number;
  readonly effects: number;
  readonly receipts: number;
  readonly crossings: number;
  readonly hunger: string;
  readonly tools: string;
  readonly hash: string;
  readonly parity: boolean;
}

function rowOf(name: string, run: MonthRun, reference: MonthRun): ScenarioRow {
  const hunger = countersOf(run.state, counterIdOf(HUNGER_ID));
  const tools = countersOf(run.state, counterIdOf(TOOLS_ID));
  return {
    name,
    advances: run.advances,
    records: run.history.length,
    processed: sumOf(run.history, (record) => record.processed.length),
    effects: sumOf(run.history, (record) => record.effects.length),
    receipts: sumOf(run.history, (record) => record.issued.length),
    crossings: sumOf(run.history, (record) => record.crossings.length),
    hunger: `${String(hunger.level)}+${String(hunger.remainder)}/${String(hunger.scale)}`,
    tools: `${String(tools.level)}+${String(tools.remainder)}/${String(tools.scale)}`,
    hash: hashState(run.state),
    parity: compareRows(run, reference),
  };
}

/** Runs the month continuously and through each partition and reference. */
export function compareMonth(): readonly ScenarioRow[] {
  const initial = monthState();
  const continuous = advanceTo(initial, MONTH_SECONDS, monthRule);
  const quarters = advancePartitioned(initial, quarterTargets(), monthRule);
  const oddCuts = advancePartitioned(initial, oddCutTargets(), monthRule);
  const reference = shortStepRun(initial, MONTH_SECONDS, monthRule);
  return [
    rowOf("continuous", continuous, continuous),
    rowOf("four-per-day", quarters, continuous),
    rowOf("odd-cuts", oddCuts, continuous),
    rowOf("short-step-1s", reference, continuous),
  ];
}

/* v8 ignore start -- @preserve: command entry point, run by node scripts/eval/village-advance.ts */
function lineOf(row: ScenarioRow): string {
  return [
    row.name,
    `advances=${String(row.advances)}`,
    `records=${String(row.records)}`,
    `processed=${String(row.processed)}`,
    `effects=${String(row.effects)}`,
    `receipts=${String(row.receipts)}`,
    `crossings=${String(row.crossings)}`,
    `hunger=${row.hunger}`,
    `tools=${row.tools}`,
    `hash=${row.hash}`,
    `parity=${String(row.parity)}`,
  ].join(" ");
}

function main(): number {
  const rows = compareMonth();
  for (const row of rows) console.log(lineOf(row));
  return rows.every((row) => row.parity) ? 0 : 1;
}

if (import.meta.main) process.exitCode = main();
/* v8 ignore stop -- @preserve */
