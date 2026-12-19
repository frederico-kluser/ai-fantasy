/**
 * Shared helpers of the ARQ-02 checkpoint tests: unwraps, the synthetic
 * campaign constants, the calendar birthday and queries over checkpoints,
 * logs and states. The scenario builder imports these helpers too.
 */
import type { Result } from "../../src/domain/result.ts";
import {
  SECONDS_PER_DAY,
  toInstant,
  type CalendarSet,
  type Instant,
} from "../../src/village/calendar.ts";
import { birthdayInYear } from "../../src/village/events.ts";
import type { ResidentId } from "../../src/village/ids.ts";
import { parseCalendarSet } from "../../src/village/schema.ts";
import {
  advanceVillage,
  type VillageAdvanceState,
  type VillageRule,
} from "../../src/village/advance.ts";
import {
  CHECKPOINT_FORMAT_VERSION,
  VILLAGE_LOG_FORMAT_VERSION,
  replayVillageHistory,
  restoreVillageCheckpoint,
  type VillageArchivePosition,
  type VillageCampaignId,
  type VillageCheckpoint,
  type VillageCheckpointBody,
  type VillageCheckpointError,
  type VillageLogPosition,
  type VillageLogRecord,
  type VillageLogSegment,
  type VillageManifest,
  type VillageReplayResult,
  type VillageRestoreResult,
} from "../../src/village/checkpoint.ts";
import type { DrawReceipt } from "../../src/village/draws.ts";
import { instant, value } from "./village.ts";

export const DAY = SECONDS_PER_DAY;
export const DAY_15 = 15 * DAY;
export const DAY_22 = 22 * DAY;
export const DAY_25 = 25 * DAY;
export const DAY_30 = 30 * DAY;
export const BIRTH_DAY_INSTANT = 19 * DAY;
export const RESERVE_AT = 10 * DAY - 1;
export const RESERVE_START = 10 * DAY;
export const RESERVE_END = DAY_22;
export const CANCEL_AT = 12 * DAY - 1;
export const SALARY_AT = 16 * DAY - 1;
export const CANCELED_AT = 28 * DAY - 1;
export const SECOND_RESERVE_AT = DAY_30 - 1;
export const SECOND_RESERVE_START = DAY_30;
export const SECOND_RESERVE_END = 35 * DAY;
export const CAMPAIGN = 7 as VillageCampaignId;
export const SEGMENT_SIZES: readonly number[] = [1, 2, 2];
export const ARCHIVE_POSITION: VillageArchivePosition = {
  nextFact: 3,
  nextNews: 1,
  diagnostics: 0,
};
const DAY_IN_YEAR = 365;
const BIRTH_SECOND = (19 - DAY_IN_YEAR) * DAY;
const REFERENCE_MONTHS: readonly number[] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/** Unwraps a successful result; a failure is a broken fixture. */
export function must<T, E>(result: Result<T, E>): T {
  if (!result.ok) throw new Error(String(result.error));
  return result.value;
}

/** Unwraps the expected failure of a result; a success is a broken fixture. */
export function mustError<T, E>(result: Result<T, E>): E {
  if (result.ok) throw new Error("expected a failure");
  return result.error;
}

export function checkpointCalendar(): CalendarSet {
  return value(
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

/** The birthday of the synthetic resident in the checkpoint campaign. */
export function birthdayInstant(): Instant {
  const birth = value(toInstant(BIRTH_SECOND));
  const occurred = value(birthdayInYear(checkpointCalendar(), birth, 1 as ResidentId, 2));
  if (occurred === null) throw new Error("the fixture birthday must exist");
  if (occurred.instant !== instant(BIRTH_DAY_INSTANT)) {
    throw new Error("the fixture birthday moved");
  }
  return occurred.instant;
}

export function day15Instant(): Instant {
  return instant(DAY_15);
}

export function archivePosition(): VillageArchivePosition {
  return { ...ARCHIVE_POSITION };
}

export interface CheckpointScenario {
  readonly initial: VillageAdvanceState;
  readonly rule: VillageRule;
  readonly states: readonly VillageAdvanceState[];
  readonly records: readonly VillageLogRecord[];
  readonly segments: readonly VillageLogSegment[];
  readonly segmentSizes: readonly number[];
  readonly campaign: VillageCampaignId;
  readonly archive: VillageArchivePosition;
  readonly day15: VillageCheckpoint;
  readonly paused: VillageCheckpoint;
  readonly manifest: VillageManifest;
  readonly day15Position: VillageLogPosition;
  readonly pausedPosition: VillageLogPosition;
}

export function checkpointBody(checkpoint: VillageCheckpoint): VillageCheckpointBody {
  return {
    formatVersion: checkpoint.formatVersion,
    campaign: checkpoint.campaign,
    clock: checkpoint.clock,
    transaction: checkpoint.transaction,
    agenda: checkpoint.agenda,
    counters: checkpoint.counters,
    paused: checkpoint.paused,
    position: checkpoint.position,
    archive: checkpoint.archive,
    versions: checkpoint.versions,
  };
}

export function stateAfter(scenario: CheckpointScenario, index: number): VillageAdvanceState {
  const state = scenario.states[index];
  if (state === undefined) throw new Error("the scenario has no state at that index");
  return state;
}

export function stateAt(
  states: readonly VillageAdvanceState[],
  index: number,
): VillageAdvanceState {
  const state = states[index];
  if (state === undefined) throw new Error("the scenario has no state at that index");
  return state;
}

export function nextCheckpointVersion(): number {
  return CHECKPOINT_FORMAT_VERSION + 1;
}

export function nextLogVersion(): number {
  return VILLAGE_LOG_FORMAT_VERSION + 1;
}

export function checkpointWithVersion(checkpoint: VillageCheckpoint, version: number): unknown {
  return { ...checkpoint, formatVersion: version };
}

export function checkpointWithoutAgenda(checkpoint: VillageCheckpoint): unknown {
  return {
    formatVersion: checkpoint.formatVersion,
    campaign: checkpoint.campaign,
    clock: checkpoint.clock,
    transaction: checkpoint.transaction,
    counters: checkpoint.counters,
    paused: checkpoint.paused,
    position: checkpoint.position,
    archive: checkpoint.archive,
    versions: checkpoint.versions,
    signature: checkpoint.signature,
  };
}

export function checkpointWithoutVersions(checkpoint: VillageCheckpoint): unknown {
  return {
    formatVersion: checkpoint.formatVersion,
    campaign: checkpoint.campaign,
    clock: checkpoint.clock,
    transaction: checkpoint.transaction,
    agenda: checkpoint.agenda,
    counters: checkpoint.counters,
    paused: checkpoint.paused,
    position: checkpoint.position,
    archive: checkpoint.archive,
    signature: checkpoint.signature,
  };
}

export function manifestWithVersion(manifest: VillageManifest, version: number): unknown {
  return { ...manifest, formatVersion: version };
}

export function segmentWithVersion(segment: VillageLogSegment, version: number): unknown {
  return { ...segment, formatVersion: version };
}

function advanceTo(
  state: VillageAdvanceState,
  target: number,
  rule: VillageRule,
): VillageAdvanceState {
  let current = state;
  let result = must(advanceVillage(current, instant(target), rule));
  while (result.outcome.kind === "THRESHOLD") {
    current = result.state;
    result = must(advanceVillage(current, instant(target), rule));
  }
  return result.state;
}

export function continueToDay30(
  state: VillageAdvanceState,
  rule: VillageRule,
): VillageAdvanceState {
  return advanceTo(state, DAY_30, rule);
}

export function processedEventIds(
  history: readonly { readonly processed: readonly { readonly eventId: number }[] }[],
): readonly number[] {
  return history.flatMap((record) => record.processed.map((entry) => entry.eventId));
}

export function processedInstantsFor(
  history: readonly {
    readonly instant: Instant;
    readonly processed: readonly { readonly eventId: number }[];
  }[],
  eventId: number,
): readonly Instant[] {
  return history
    .filter((record) => record.processed.some((entry) => entry.eventId === eventId))
    .map((record) => record.instant);
}

export function latestDrawReceipt(state: VillageAdvanceState): DrawReceipt | undefined {
  const receipts = state.transaction.draws.receipts;
  return receipts[receipts.length - 1];
}

export function drawReceiptCount(state: VillageAdvanceState): number {
  return state.transaction.draws.receipts.length;
}

export function countersOf(
  checkpoint: VillageCheckpoint,
): readonly { readonly id: number; readonly level: number; readonly remainder: number }[] {
  return checkpoint.counters.map(({ id, level, remainder }) => ({ id, level, remainder }));
}

export function pendingEventIds(checkpoint: VillageCheckpoint): readonly number[] {
  return checkpoint.agenda.entries.map((entry) => entry.eventId);
}

export function cancelledMarkers(
  checkpoint: VillageCheckpoint,
): readonly { readonly eventId: number; readonly revision: number }[] {
  return checkpoint.agenda.cancelled.map(({ eventId, revision }) => ({ eventId, revision }));
}

export function reservationCount(checkpoint: VillageCheckpoint): number {
  return checkpoint.transaction.reservations.length;
}

export function restoreDay15(
  scenario: CheckpointScenario,
  segments: readonly VillageLogSegment[] = scenario.segments,
): Result<VillageRestoreResult, VillageCheckpointError> {
  return restoreVillageCheckpoint({
    manifest: scenario.manifest,
    checkpoint: scenario.day15,
    segments,
  });
}

export function replayFromOrigin(
  scenario: CheckpointScenario,
  segments: readonly VillageLogSegment[] = scenario.segments,
): Result<VillageReplayResult, VillageCheckpointError> {
  return replayVillageHistory({
    initialState: scenario.initial,
    manifest: scenario.manifest,
    segments,
  });
}
