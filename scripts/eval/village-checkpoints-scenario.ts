/**
 * Deterministic synthetic campaign for the ARQ-02 example archive: a day-15
 * checkpoint before a birthday, a reservation with its tie-break draw, a
 * cancellation marker, a paused checkpoint, a resume and a pending pair of
 * events that creates the next draw after the recorded pages end. Every
 * value is synthetic; no clock, network, key or model is used.
 */
import {
  SECONDS_PER_DAY,
  VILLAGE_LOG_ORIGIN,
  advanceVillage,
  birthdayInYear,
  captureVillageCheckpoint,
  confirmVillageManifest,
  createPassiveCounter,
  createTransactionState,
  createVillageAdvanceState,
  emptyAgenda,
  parseCalendarSet,
  recordVillageAdvance,
  recordVillagePause,
  scheduleEvent,
  sealVillageLogSegment,
  toInstant,
  type AccountId,
  type CalendarSet,
  type Instant,
  type OperationId,
  type PassiveCounter,
  type PassiveCounterId,
  type ResidentId,
  type ResourceId,
  type ScheduleAgenda,
  type VillageAdvanceState,
  type VillageArchivePosition,
  type VillageCampaignId,
  type VillageCheckpoint,
  type VillageDecision,
  type VillageFactId,
  type VillageLogRecord,
  type VillageLogSegment,
  type VillageManifest,
  type VillageRule,
} from "@ai-fantasy/engine";

const DAY = SECONDS_PER_DAY;
const DAY_15 = 15 * DAY;
const DAY_22 = 22 * DAY;
const DAY_25 = 25 * DAY;
const DAY_30 = 30 * DAY;
const BIRTH_DAY_INSTANT = 19 * DAY;
const BIRTH_SECOND = (19 - 365) * DAY;
const RESERVE_AT = 10 * DAY - 1;
const RESERVE_START = 10 * DAY;
const RESERVE_END = DAY_22;
const CANCEL_AT = 12 * DAY - 1;
const SALARY_AT = 16 * DAY - 1;
const CANCELED_AT = 28 * DAY - 1;
const SECOND_RESERVE_AT = DAY_30 - 1;
const SECOND_RESERVE_START = DAY_30;
const SECOND_RESERVE_END = 35 * DAY;
export const CAMPAIGN = 7 as VillageCampaignId;
const SEGMENT_SIZES: readonly number[] = [1, 2, 2];
const ARCHIVE_DAY_15: VillageArchivePosition = { nextFact: 3, nextNews: 1, diagnostics: 0 };
const ARCHIVE_PAUSED: VillageArchivePosition = { nextFact: 4, nextNews: 2, diagnostics: 1 };
const REFERENCE_MONTHS: readonly number[] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

export function must<T>(
  result:
    { readonly ok: true; readonly value: T } | { readonly ok: false; readonly error: unknown },
): T {
  if (!result.ok) throw new Error(String(result.error));
  return result.value;
}

function second(value: number): Instant {
  return must(toInstant(value));
}

function scenarioCalendar(): CalendarSet {
  return must(
    parseCalendarSet({
      epoch: { date: { year: 2, month: 1, day: 1 }, calendarVersion: 1 },
      versions: [
        {
          id: 1,
          validFrom: 0,
          anchor: { year: 2, month: 1, day: 1 },
          months: REFERENCE_MONTHS,
          suppressedBirthday: "NEXT_VALID_DAY",
        },
      ],
    }),
  );
}

function birthdayAt(): Instant {
  const occurred = must(
    birthdayInYear(scenarioCalendar(), second(BIRTH_SECOND), 1 as ResidentId, 2),
  );
  if (occurred === null || occurred.instant !== second(BIRTH_DAY_INSTANT)) {
    throw new Error("the example birthday moved");
  }
  return occurred.instant;
}

function eventId(value: number): VillageFactId {
  return value as VillageFactId;
}

function operationId(value: number): OperationId {
  return value as OperationId;
}

function accountId(value: number): AccountId {
  return value as AccountId;
}

function resourceId(value: number): ResourceId {
  return value as ResourceId;
}

function agendaOf(): ScheduleAgenda {
  const specs: readonly (readonly [
    number,
    number,
    "APPLY_SHOCKS" | "SETTLE_TRANSFERS" | "COLLECT_INTENTS",
  ])[] = [
    [1, birthdayAt(), "APPLY_SHOCKS"],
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
  for (const [id, at, phase] of specs) {
    agenda = must(
      scheduleEvent(agenda, { eventId: eventId(id), instant: second(at), phase }),
    ).agenda;
  }
  return agenda;
}

function countersOf(): readonly PassiveCounter[] {
  return [
    must(
      createPassiveCounter({
        id: 1 as PassiveCounterId,
        level: 10,
        remainder: 2,
        rate: 3,
        scale: 7,
        min: 0,
        max: 1_000_000,
        thresholds: [],
      }),
    ),
    must(
      createPassiveCounter({
        id: 2 as PassiveCounterId,
        level: 5,
        remainder: 7,
        rate: 1,
        scale: 60,
        min: 0,
        max: 100_000,
        thresholds: [],
      }),
    ),
  ];
}

function reserveDecision(op: number, holder: number, start: number, end: number): VillageDecision {
  return {
    intentions: [
      {
        operationId: operationId(op),
        right: 1,
        urgency: 1,
        deadline: null,
        waiting: 0,
        cause: null,
        lines: [
          {
            kind: "RESERVE",
            resource: resourceId(1),
            holder: accountId(holder),
            quantity: 1,
            start: second(start),
            end: second(end),
          },
        ],
      },
    ],
  };
}

function decisionFor(id: number): VillageDecision {
  if (id === 1) {
    return {
      shocks: [{ operationId: operationId(1), account: accountId(1), delta: 1, cause: null }],
    };
  }
  if (id === 2) {
    return {
      shocks: [{ operationId: operationId(2), account: accountId(1), delta: 9, cause: null }],
    };
  }
  if (id === 3) {
    return {
      contracts: [
        {
          operationId: operationId(3),
          debtor: accountId(1),
          creditor: accountId(2),
          amount: 7,
          cause: null,
        },
      ],
    };
  }
  if (id === 5) {
    return { actions: [{ kind: "CANCEL", eventId: eventId(4), expectedRevision: 1 }] };
  }
  if (id === 6) return reserveDecision(6, 1, RESERVE_START, RESERVE_END);
  if (id === 7) return reserveDecision(7, 2, RESERVE_START, RESERVE_END);
  if (id === 8) return reserveDecision(8, 1, SECOND_RESERVE_START, SECOND_RESERVE_END);
  if (id === 9) return reserveDecision(9, 2, SECOND_RESERVE_START, SECOND_RESERVE_END);
  return {};
}

const rule: VillageRule = (entry) => decisionFor(entry.eventId);

function initialOf(): VillageAdvanceState {
  const transaction = must(
    createTransactionState({
      instant: second(0),
      drawKey: { low: 1, high: 2 },
      balances: [
        { account: accountId(1), amount: 20 },
        { account: accountId(2), amount: 0 },
      ],
      resources: [{ resource: resourceId(1), capacity: 1 }],
    }),
  );
  return must(
    createVillageAdvanceState({
      instant: second(0),
      transaction,
      agenda: agendaOf(),
      counters: countersOf(),
      paused: false,
    }),
  );
}

function stateAt(states: readonly VillageAdvanceState[], index: number): VillageAdvanceState {
  const state = states[index];
  if (state === undefined) throw new Error("the example has no state at that index");
  return state;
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
  return segments;
}

function advanceToDay30(state: VillageAdvanceState): VillageAdvanceState {
  let current = state;
  let result = must(advanceVillage(current, second(DAY_30), rule));
  while (result.outcome.kind === "THRESHOLD") {
    current = result.state;
    result = must(advanceVillage(current, second(DAY_30), rule));
  }
  return result.state;
}

export interface ExampleDocuments {
  readonly initial: VillageAdvanceState;
  readonly segments: readonly VillageLogSegment[];
  readonly day15: VillageCheckpoint;
  readonly paused: VillageCheckpoint;
  readonly manifest: VillageManifest;
}

function recordRun(initial: VillageAdvanceState): {
  readonly states: readonly VillageAdvanceState[];
  readonly records: readonly VillageLogRecord[];
} {
  let state = initial;
  const states: VillageAdvanceState[] = [state];
  const records: VillageLogRecord[] = [];
  const advance = (target: number): void => {
    const capture = must(recordVillageAdvance(state, second(target), rule));
    state = capture.state;
    states.push(state);
    records.push(capture.record);
  };
  const pause = (paused: boolean): void => {
    const capture = must(recordVillagePause(state, paused));
    state = capture.state;
    states.push(state);
    records.push(capture.record);
  };
  advance(DAY_15);
  advance(DAY_22);
  pause(true);
  pause(false);
  advance(DAY_25);
  return { states, records };
}

function sealDocuments(
  states: readonly VillageAdvanceState[],
  segments: readonly VillageLogSegment[],
): Omit<ExampleDocuments, "initial" | "segments"> {
  const day15 = must(
    captureVillageCheckpoint({
      campaign: CAMPAIGN,
      state: stateAt(states, 1),
      position: { records: 1, root: segments[0]?.digest ?? "" },
      archive: ARCHIVE_DAY_15,
    }),
  );
  const paused = must(
    captureVillageCheckpoint({
      campaign: CAMPAIGN,
      state: stateAt(states, 3),
      position: { records: 3, root: segments[1]?.digest ?? "" },
      archive: ARCHIVE_PAUSED,
    }),
  );
  const manifest = must(
    confirmVillageManifest({ campaign: CAMPAIGN, segments, checkpoints: [day15, paused] }),
  );
  return { day15, paused, manifest };
}

/** Records the five commands and returns the example documents in memory. */
export function buildExampleDocuments(): ExampleDocuments {
  const initial = initialOf();
  const run = recordRun(initial);
  const segments = sealSegments(run.records);
  const sealed = sealDocuments(run.states, segments);
  return { initial, segments, ...sealed };
}

export function continueToDay30(state: VillageAdvanceState): VillageAdvanceState {
  return advanceToDay30(state);
}
