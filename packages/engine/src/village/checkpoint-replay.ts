/**
 * Replay of one recorded village command (ARQ-02). The replay rule consumes
 * the recorded decisions in order, re-executes the closed advance or pause
 * through the same public engine, and compares decision use, outcome, causal
 * history, next wake and canonical state hash. The first divergent field is
 * returned as a value with its log position; nothing is published on failure.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { hashState } from "../session/hash.ts";
import type { Instant } from "./calendar.ts";
import {
  advanceVillage,
  setOperatorPause,
  type VillageAdvanceError,
  type VillageAdvanceOutcome,
  type VillageAdvanceRecord,
  type VillageAdvanceState,
  type VillageAdvanceWake,
  type VillageRule,
} from "./advance.ts";
import { nextWakeOf } from "./advance-state.ts";
import type {
  VillageCheckpointError,
  VillageLogRecord,
  VillageRecordedDecision,
} from "./checkpoint-types.ts";
import { describeVillageValue, sameVillageValue } from "./checkpoint-shared.ts";

/** Closed result of advancing through threshold wakes to one target. */
export interface AdvanceLoop {
  readonly state: VillageAdvanceState;
  readonly outcome: VillageAdvanceOutcome;
  readonly history: readonly VillageAdvanceRecord[];
  readonly nextWake: VillageAdvanceWake | null;
}

/** Advances to a target, resuming every threshold wake and keeping the history. */
export function advanceLoop(
  initial: VillageAdvanceState,
  target: Instant,
  rule: VillageRule,
): Result<AdvanceLoop, VillageAdvanceError> {
  let current = initial;
  let collected: VillageAdvanceRecord[] = [];
  let result = advanceVillage(current, target, rule);
  while (result.ok && result.value.outcome.kind === "THRESHOLD") {
    collected = [...collected, ...result.value.history];
    current = result.value.state;
    result = advanceVillage(current, target, rule);
  }
  if (!result.ok) return result;
  return ok({
    state: result.value.state,
    outcome: result.value.outcome,
    history: [...collected, ...result.value.history],
    nextWake: result.value.nextWake,
  });
}

interface DivergenceDetail {
  readonly position: number;
  readonly field: string;
  readonly expected?: unknown;
  readonly actual?: unknown;
  readonly instant?: Instant;
  readonly advance?: VillageAdvanceError;
}

function divergenceError(detail: DivergenceDetail): VillageCheckpointError {
  const error: { -readonly [K in keyof VillageCheckpointError]: VillageCheckpointError[K] } = {
    code: "REPLAY_DIVERGENCE",
    position: detail.position,
    field: detail.field,
  };
  if (detail.expected !== undefined) error.expected = describeVillageValue(detail.expected);
  if (detail.actual !== undefined) error.actual = describeVillageValue(detail.actual);
  if (detail.instant !== undefined) error.instant = detail.instant;
  if (detail.advance !== undefined) error.advance = detail.advance;
  return error;
}

function valueDivergence(
  position: number,
  field: string,
  expected: unknown,
  actual: unknown,
): VillageCheckpointError | null {
  return sameVillageValue(expected, actual)
    ? null
    : divergenceError({ position, field, expected, actual });
}

function firstError(
  errors: readonly (VillageCheckpointError | null)[],
): VillageCheckpointError | null {
  return errors.find((error) => error !== null) ?? null;
}

interface DecisionCursor {
  readonly decisions: readonly VillageRecordedDecision[];
  next: number;
  unmatched: boolean;
}

function replayRuleFor(cursor: DecisionCursor): VillageRule {
  return (entry) => {
    const expected = cursor.decisions[cursor.next];
    if (expected !== undefined && sameVillageValue(expected.entry, entry)) {
      cursor.next += 1;
      return expected.decision;
    }
    cursor.unmatched = true;
    return {};
  };
}

function decisionDivergence(
  position: number,
  decisions: readonly VillageRecordedDecision[],
  cursor: DecisionCursor,
): VillageCheckpointError | null {
  if (!cursor.unmatched && cursor.next === decisions.length) return null;
  return divergenceError({
    position,
    field: "decisions",
    expected: decisions,
    actual: { used: cursor.next, unmatched: cursor.unmatched },
  });
}

const HISTORY_FIELDS = [
  "instant",
  "processed",
  "issued",
  "replayed",
  "effects",
  "draws",
  "crossings",
] as const;

interface HistoryFailure {
  readonly field: string;
  readonly instant?: Instant;
}

function recordHistoryFailure(
  before: VillageAdvanceRecord,
  after: VillageAdvanceRecord,
  index: number,
): HistoryFailure | null {
  if (sameVillageValue(before, after)) return null;
  const name = HISTORY_FIELDS.find((field) => !sameVillageValue(before[field], after[field]));
  return {
    field: name === undefined ? `history[${index}]` : `history[${index}].${name}`,
    instant: before.instant,
  };
}

function historyFailure(
  expected: readonly VillageAdvanceRecord[],
  actual: readonly VillageAdvanceRecord[],
): HistoryFailure | null {
  const length = Math.min(expected.length, actual.length);
  for (let index = 0; index < length; index += 1) {
    const before = expected[index];
    const after = actual[index];
    if (before === undefined || after === undefined) return { field: "history.length" };
    const failure = recordHistoryFailure(before, after, index);
    if (failure !== null) return failure;
  }
  return expected.length === actual.length ? null : { field: "history.length" };
}

function historyDivergence(
  position: number,
  expected: readonly VillageAdvanceRecord[],
  actual: readonly VillageAdvanceRecord[],
): VillageCheckpointError | null {
  const failure = historyFailure(expected, actual);
  if (failure === null) return null;
  return divergenceError({
    position,
    field: failure.field,
    expected: hashState(expected),
    actual: hashState(actual),
    ...(failure.instant === undefined ? {} : { instant: failure.instant }),
  });
}

function advanceReplayFailure(
  position: number,
  target: Instant,
  decisions: readonly VillageRecordedDecision[],
  cursor: DecisionCursor,
  error: VillageAdvanceError,
): VillageCheckpointError {
  if (cursor.unmatched) {
    return divergenceError({
      position,
      field: "decisions",
      expected: decisions,
      actual: { used: cursor.next, unmatched: true },
    });
  }
  return divergenceError({ position, field: "advance", instant: target, advance: error });
}

function replayAdvance(
  state: VillageAdvanceState,
  record: VillageLogRecord,
  target: Instant,
  position: number,
): Result<ReplayStep, VillageCheckpointError> {
  const cursor: DecisionCursor = { decisions: record.decisions, next: 0, unmatched: false };
  const loop = advanceLoop(state, target, replayRuleFor(cursor));
  if (!loop.ok) {
    return err(advanceReplayFailure(position, target, record.decisions, cursor, loop.error));
  }
  const failure = firstError([
    decisionDivergence(position, record.decisions, cursor),
    valueDivergence(position, "outcome", record.outcome, loop.value.outcome),
    historyDivergence(position, record.history, loop.value.history),
    valueDivergence(position, "nextWake", record.nextWake, loop.value.nextWake),
    valueDivergence(position, "stateHash", record.stateHash, hashState(loop.value.state)),
  ]);
  if (failure !== null) return err(failure);
  return ok({ state: loop.value.state, history: loop.value.history });
}

function replayPause(
  state: VillageAdvanceState,
  record: VillageLogRecord,
  paused: boolean,
  position: number,
): Result<ReplayStep, VillageCheckpointError> {
  const next = setOperatorPause(state, paused);
  const failure = firstError([
    valueDivergence(position, "decisions", record.decisions, []),
    valueDivergence(position, "outcome", record.outcome, null),
    valueDivergence(position, "history", record.history, []),
    valueDivergence(position, "nextWake", record.nextWake, nextWakeOf(next)),
    valueDivergence(position, "stateHash", record.stateHash, hashState(next)),
  ]);
  if (failure !== null) return err(failure);
  return ok({ state: next, history: [] });
}

/** State and replayed history of one successfully verified record. */
export interface ReplayStep {
  readonly state: VillageAdvanceState;
  readonly history: readonly VillageAdvanceRecord[];
}

/** Replays one log record and reports its first divergent field, if any. */
export function replayLogRecord(
  state: VillageAdvanceState,
  record: VillageLogRecord,
  position: number,
): Result<ReplayStep, VillageCheckpointError> {
  if (record.command.kind === "PAUSE") {
    return replayPause(state, record, record.command.paused, position);
  }
  return replayAdvance(state, record, record.command.target, position);
}
