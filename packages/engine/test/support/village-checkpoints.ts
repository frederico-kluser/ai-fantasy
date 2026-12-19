/**
 * Synthetic campaign, corruptible copies and unwrap helpers for the ARQ-02
 * checkpoint tests. Every value is synthetic: a day-15 checkpoint before a
 * birthday, a reservation with its tie-break draw, a cancellation, a pause and
 * a pending pair of events that creates the next draw after the log ends.
 */
import {
  createVillageAdvanceState,
  type PassiveCounter,
  type VillageAdvanceState,
  type VillageDecision,
  type VillageRule,
} from "../../src/village/advance.ts";
import { createTransactionState } from "../../src/village/transactions.ts";
import {
  captureVillageCheckpoint,
  confirmVillageManifest,
  recordVillageAdvance,
  recordVillagePause,
  sealVillageLogSegment,
  VILLAGE_LOG_ORIGIN,
  type VillageCheckpoint,
  type VillageCommandCapture,
  type VillageLogRecord,
  type VillageLogSegment,
  type VillageManifest,
} from "../../src/village/checkpoint.ts";
import { emptyAgenda, type ScheduleAgenda } from "../../src/village/schedule.ts";
import {
  balance,
  contract,
  intention,
  reserveLine,
  resource,
  shock,
} from "./village-transactions.ts";
import { counter } from "./village-advance.ts";
import { factId, schedule } from "./village-schedule.ts";
import {
  ARCHIVE_POSITION,
  BIRTH_DAY_INSTANT,
  CAMPAIGN,
  CANCEL_AT,
  CANCELED_AT,
  DAY_15,
  DAY_22,
  DAY_25,
  RESERVE_AT,
  RESERVE_END,
  RESERVE_START,
  SALARY_AT,
  SECOND_RESERVE_AT,
  SECOND_RESERVE_END,
  SECOND_RESERVE_START,
  SEGMENT_SIZES,
  must,
  stateAt,
  type CheckpointScenario,
} from "./village-checkpoint-helpers.ts";
import { instant } from "./village.ts";

export * from "./village-checkpoint-helpers.ts";

function checkpointAgenda(): ScheduleAgenda {
  const entries: readonly (readonly [
    number,
    number,
    "APPLY_SHOCKS" | "SETTLE_TRANSFERS" | "COLLECT_INTENTS",
  ])[] = [
    [1, BIRTH_DAY_INSTANT, "APPLY_SHOCKS"],
    [2, SALARY_AT, "APPLY_SHOCKS"],
    [3, SALARY_AT, "SETTLE_TRANSFERS"],
    [4, CANCELED_AT, "APPLY_SHOCKS"],
    [5, CANCEL_AT, "APPLY_SHOCKS"],
    [6, RESERVE_AT, "COLLECT_INTENTS"],
    [7, RESERVE_AT, "COLLECT_INTENTS"],
    [8, SECOND_RESERVE_AT, "COLLECT_INTENTS"],
    [9, SECOND_RESERVE_AT, "COLLECT_INTENTS"],
  ];
  let agenda = emptyAgenda();
  for (const [eventId, at, phase] of entries) {
    agenda = schedule(agenda, eventId, at, phase).agenda;
  }
  return agenda;
}

function scenarioCounters(): readonly PassiveCounter[] {
  return [
    counter({ id: 1, level: 10, remainder: 2, scale: 7, rate: 3, max: 1_000_000 }),
    counter({ id: 2, level: 5, remainder: 7, scale: 60, rate: 1, max: 100_000 }),
  ];
}

function reserveDecision(
  operationId: number,
  holder: number,
  start: number,
  end: number,
): VillageDecision {
  return {
    intentions: [
      intention({
        operationId,
        lines: [reserveLine(1, holder, 1, start, end)],
      }),
    ],
  };
}

function decisionFor(eventId: number): VillageDecision {
  if (eventId === 1) return { shocks: [shock(1, 1, 1)] };
  if (eventId === 2) return { shocks: [shock(2, 1, 9)] };
  if (eventId === 3) return { contracts: [contract(3, 1, 2, 7)] };
  if (eventId === 5) {
    return { actions: [{ kind: "CANCEL", eventId: factId(4), expectedRevision: 1 }] };
  }
  if (eventId === 6) return reserveDecision(6, 1, RESERVE_START, RESERVE_END);
  if (eventId === 7) return reserveDecision(7, 2, RESERVE_START, RESERVE_END);
  if (eventId === 8) return reserveDecision(8, 1, SECOND_RESERVE_START, SECOND_RESERVE_END);
  if (eventId === 9) return reserveDecision(9, 2, SECOND_RESERVE_START, SECOND_RESERVE_END);
  return {};
}

export const checkpointRule: VillageRule = (entry) => decisionFor(entry.eventId);

function initialState(): VillageAdvanceState {
  const transaction = must(
    createTransactionState({
      instant: instant(0),
      drawKey: { low: 1, high: 2 },
      balances: [balance(1, 20), balance(2, 0)],
      resources: [resource(1, 1)],
    }),
  );
  return must(
    createVillageAdvanceState({
      instant: instant(0),
      transaction,
      agenda: checkpointAgenda(),
      counters: scenarioCounters(),
      paused: false,
    }),
  );
}

interface ScenarioCommand {
  readonly kind: "ADVANCE" | "PAUSE";
  readonly target?: number;
  readonly paused?: boolean;
}

const COMMANDS: readonly ScenarioCommand[] = [
  { kind: "ADVANCE", target: DAY_15 },
  { kind: "ADVANCE", target: DAY_22 },
  { kind: "PAUSE", paused: true },
  { kind: "PAUSE", paused: false },
  { kind: "ADVANCE", target: DAY_25 },
];

function applyCommand(state: VillageAdvanceState, command: ScenarioCommand): VillageCommandCapture {
  if (command.kind === "PAUSE") return must(recordVillagePause(state, command.paused ?? false));
  if (command.target === undefined) throw new Error("an advance command needs a target");
  return must(recordVillageAdvance(state, instant(command.target), checkpointRule));
}

function sealSegments(records: readonly VillageLogRecord[]): readonly VillageLogSegment[] {
  const segments: VillageLogSegment[] = [];
  let previous = VILLAGE_LOG_ORIGIN;
  let first = 1;
  let offset = 0;
  for (const size of SEGMENT_SIZES) {
    const sealed = must(
      sealVillageLogSegment({
        sequence: segments.length,
        first,
        previous,
        records: records.slice(offset, offset + size),
      }),
    );
    segments.push(sealed);
    previous = sealed.digest;
    first += size;
    offset += size;
  }
  if (offset !== records.length) throw new Error("the segment sizes do not cover the records");
  return segments;
}

interface ScenarioSeals {
  readonly day15Position: { readonly records: number; readonly root: string };
  readonly pausedPosition: { readonly records: number; readonly root: string };
  readonly day15: VillageCheckpoint;
  readonly paused: VillageCheckpoint;
  readonly manifest: VillageManifest;
}

function scenarioSeals(
  states: readonly VillageAdvanceState[],
  segments: readonly VillageLogSegment[],
): ScenarioSeals {
  const day15Position = { records: 1, root: segments[0]?.digest ?? "" };
  const pausedPosition = { records: 3, root: segments[1]?.digest ?? "" };
  const day15 = must(
    captureVillageCheckpoint({
      campaign: CAMPAIGN,
      state: stateAt(states, 1),
      position: day15Position,
      archive: ARCHIVE_POSITION,
    }),
  );
  const paused = must(
    captureVillageCheckpoint({
      campaign: CAMPAIGN,
      state: stateAt(states, 3),
      position: pausedPosition,
      archive: ARCHIVE_POSITION,
    }),
  );
  const manifest = must(
    confirmVillageManifest({ campaign: CAMPAIGN, segments, checkpoints: [day15, paused] }),
  );
  return { day15Position, pausedPosition, day15, paused, manifest };
}

/** Records the five commands and seals the three pages, day-15 checkpoint included. */
export function buildCheckpointScenario(): CheckpointScenario {
  let state = initialState();
  const states: VillageAdvanceState[] = [state];
  const records: VillageLogRecord[] = [];
  for (const command of COMMANDS) {
    const capture = applyCommand(state, command);
    state = capture.state;
    states.push(state);
    records.push(capture.record);
  }
  const segments = sealSegments(records);
  const seals = scenarioSeals(states, segments);
  return {
    initial: stateAt(states, 0),
    rule: checkpointRule,
    states,
    records,
    segments,
    segmentSizes: SEGMENT_SIZES,
    campaign: CAMPAIGN,
    archive: ARCHIVE_POSITION,
    day15: seals.day15,
    paused: seals.paused,
    manifest: seals.manifest,
    day15Position: seals.day15Position,
    pausedPosition: seals.pausedPosition,
  };
}

/** A confirmed copy whose second record carries a different state hash. */
export function archiveWithWrongStateHash(scenario: CheckpointScenario): {
  readonly segments: readonly VillageLogSegment[];
  readonly manifest: VillageManifest;
} {
  const records = scenario.records.map((record, index) =>
    index === 1
      ? {
          ...record,
          stateHash:
            record.stateHash === "0000000000000000" ? "0000000000000001" : "0000000000000000",
        }
      : record,
  );
  const segments = sealSegments(records);
  const manifest = must(
    confirmVillageManifest({
      campaign: scenario.campaign,
      segments,
      checkpoints: [scenario.day15],
    }),
  );
  return { segments, manifest };
}

function corruptFirstRecord(segment: VillageLogSegment): VillageLogSegment {
  const first = segment.records[0];
  if (first === undefined) throw new Error("a corruptible segment must have a record");
  return {
    ...segment,
    records: [{ ...first, stateHash: "0000000000000000" }, ...segment.records.slice(1)],
  };
}

/** Copy of the segments with the second page's first record altered. */
export function segmentsWithCorruptRecord(
  scenario: CheckpointScenario,
): readonly VillageLogSegment[] {
  return scenario.segments.map((segment, index) =>
    index === 1 ? corruptFirstRecord(segment) : segment,
  );
}

/** Copy of the segments with the last page's final record removed. */
export function truncatedLastSegment(scenario: CheckpointScenario): readonly VillageLogSegment[] {
  return scenario.segments.map((segment, index) =>
    index === scenario.segments.length - 1
      ? { ...segment, records: segment.records.slice(0, -1) }
      : segment,
  );
}
