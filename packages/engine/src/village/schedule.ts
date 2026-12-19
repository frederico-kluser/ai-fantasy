/**
 * Logical agenda of a village campaign (village.md §3.4, ADR 0036, TEM-03).
 * An entry is ordered by second, causal wave, phase, event id and revision.
 * Scheduling, rescheduling and cancellation are pure value operations: a
 * superseded revision is removed at once, a cancellation marker makes a second
 * cancellation innocuous, and the agenda never depends on insertion order or
 * on iteration order of a collection. Running an instant lives in
 * `schedule-run.ts` and owns the causal waves and their limits.
 */
import { compareIds } from "../domain/ids.ts";
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Err, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import type { VillageFactId } from "./ids.ts";

/** Ordered phases of one instant (village.md §3.4). */
export const SCHEDULE_PHASES = [
  "CLOSE_INTERVALS",
  "APPLY_SHOCKS",
  "SETTLE_TRANSFERS",
  "ASSESS_OVERDUE",
  "FREEZE_READINGS",
  "COLLECT_INTENTS",
  "ARBITRATE",
] as const;

/** One phase inside an instant; the array order is the tie key. */
export type SchedulePhase = (typeof SCHEDULE_PHASES)[number];

/**
 * Bounds of one cascade (R04: 64 waves and 65,536 entries per instant are
 * initial test parameters). The caller may lower them for tests or a profile;
 * the defaults are the contract until a profile says otherwise.
 */
export interface ScheduleLimits {
  readonly maxEventsPerInstant: number;
  readonly maxChildrenPerEvent: number;
  readonly maxCausalWave: number;
}

/** Initial limits: 64 waves (0 to 63), 65,536 events and children per event. */
export const DEFAULT_SCHEDULE_LIMITS: ScheduleLimits = {
  maxEventsPerInstant: 65_536,
  maxChildrenPerEvent: 256,
  maxCausalWave: 63,
};

/** Largest revision of one event (u32); an increment past it is refused. */
export const MAX_EVENT_REVISION = 4_294_967_295;

/** The immediate cause of an entry: the event and revision that scheduled it. */
export interface ScheduleCause {
  readonly eventId: VillageFactId;
  readonly revision: number;
}

/** One pending entry of the agenda. */
export interface ScheduleEntry {
  readonly eventId: VillageFactId;
  /** Revision 1 is the first schedule; each reschedule increments it. */
  readonly revision: number;
  readonly instant: Instant;
  /** Causal wave inside the instant: 0 for an external schedule, parent + 1 for children. */
  readonly wave: number;
  readonly phase: SchedulePhase;
  /** Direct cause; null for an event scheduled from outside an instant batch. */
  readonly cause: ScheduleCause | null;
}

/** A cancellation marker: the latest revision of an event that was cancelled. */
export interface CancelledSchedule {
  readonly eventId: VillageFactId;
  readonly revision: number;
}

/**
 * The logical agenda: pending entries sorted by the canonical key and the
 * cancellation marker of each cancelled event, sorted by event id. No ghost of
 * a superseded revision stays in the queue.
 */
export interface ScheduleAgenda {
  readonly entries: readonly ScheduleEntry[];
  readonly cancelled: readonly CancelledSchedule[];
}

/** A new event from outside the cascade of an instant. */
export interface ScheduleRequest {
  readonly eventId: VillageFactId;
  readonly instant: Instant;
  readonly phase: SchedulePhase;
}

/** A revision change of an existing event, guarded by the expected revision. */
export interface RescheduleRequest {
  readonly eventId: VillageFactId;
  readonly expectedRevision: number;
  readonly instant: Instant;
  readonly phase: SchedulePhase;
}

/** A cancellation guarded by the expected revision. */
export interface CancelRequest {
  readonly eventId: VillageFactId;
  readonly expectedRevision: number;
}

/** What a cancellation did: it changed the agenda, repeated one or ignored a stale one. */
export type CancelOutcome = "CANCELLED" | "ALREADY_CANCELLED" | "STALE";

/** Expected failures of the schedule protocol, as values. */
export type ScheduleErrorCode =
  | "INVALID_EVENT_ID"
  | "INVALID_INSTANT"
  | "INVALID_PHASE"
  | "INVALID_REVISION"
  | "EVENT_EXISTS"
  | "UNKNOWN_EVENT"
  | "EVENT_CANCELLED"
  | "STALE_REVISION"
  | "REVISION_EXHAUSTED"
  | "EVENT_LIMIT"
  | "CHILD_LIMIT"
  | "CASCADE_LIMIT"
  | "PAST_INSTANT"
  | "EARLIER_EVENT_PENDING";

/**
 * A schedule failure with the smallest reproduccible diagnosis: the event,
 * instant, previous revision and causal chain of a cascade error.
 */
export interface ScheduleError {
  readonly code: ScheduleErrorCode;
  readonly eventId?: VillageFactId;
  readonly instant?: Instant;
  readonly previousRevision?: number;
  readonly chain?: readonly ScheduleCause[];
}

/** One effect a rule returns for the event it just processed. */
export type ScheduleAction =
  | ({ readonly kind: "SCHEDULE" } & ScheduleRequest)
  | ({ readonly kind: "RESCHEDULE" } & RescheduleRequest)
  | ({ readonly kind: "CANCEL" } & CancelRequest);

/** A pure rule of an event; it returns at most the child actions of that event. */
export type ScheduleRule = (entry: ScheduleEntry) => readonly ScheduleAction[];

/** The outcome of running one instant: the new agenda and the entries consumed in order. */
export interface ScheduleRun {
  readonly agenda: ScheduleAgenda;
  readonly processed: readonly ScheduleEntry[];
}

/** An empty agenda, before any event is scheduled. */
export function emptyAgenda(): ScheduleAgenda {
  return { entries: [], cancelled: [] };
}

/** Whether a value is a campaign fact id (safe integer ≥ 0). */
export function isValidEventId(eventId: VillageFactId): boolean {
  return Number.isSafeInteger(eventId) && eventId >= 0;
}

/** Whether a value is a schedule instant (safe integer second ≥ 0). */
export function isValidInstant(instant: Instant): boolean {
  return Number.isSafeInteger(instant) && instant >= 0;
}

/** Whether a value is one of the declared phases. */
export function isValidPhase(phase: SchedulePhase): boolean {
  return SCHEDULE_PHASES.includes(phase);
}

/** Whether a value is a revision in 1..u32 max. */
export function isValidRevision(revision: number): boolean {
  return Number.isSafeInteger(revision) && revision >= 1 && revision <= MAX_EVENT_REVISION;
}

/** Builds a diagnostic error value without wrapping it in a Result. */
export function scheduleFailure(
  code: ScheduleErrorCode,
  extra: Omit<ScheduleError, "code"> = {},
): ScheduleError {
  return { code, ...extra };
}

function failure(
  code: ScheduleErrorCode,
  extra: Omit<ScheduleError, "code"> = {},
): Err<ScheduleError> {
  return err(scheduleFailure(code, extra));
}

function compareNumbers(first: number, second: number): number {
  return first === second ? 0 : first < second ? -1 : 1;
}

/**
 * Canonical order of the agenda: second, causal wave, phase, event id and
 * revision. The comparator is total over valid entries and independent of
 * insertion order.
 */
export function compareScheduleEntries(first: ScheduleEntry, second: ScheduleEntry): number {
  const instantOrder = compareNumbers(first.instant, second.instant);
  if (instantOrder !== 0) return instantOrder;
  const waveOrder = compareNumbers(first.wave, second.wave);
  if (waveOrder !== 0) return waveOrder;
  const phaseOrder = compareNumbers(
    SCHEDULE_PHASES.indexOf(first.phase),
    SCHEDULE_PHASES.indexOf(second.phase),
  );
  if (phaseOrder !== 0) return phaseOrder;
  const eventOrder = compareIds(first.eventId, second.eventId);
  if (eventOrder !== 0) return eventOrder;
  return compareNumbers(first.revision, second.revision);
}

/** Inserts one entry in the canonical position of a sorted list. */
export function insertScheduleEntry(
  entries: readonly ScheduleEntry[],
  entry: ScheduleEntry,
): readonly ScheduleEntry[] {
  let low = 0;
  let high = entries.length;
  while (low < high) {
    const middle = (low + high) >>> 1;
    if (compareScheduleEntries(itemAt(entries, middle), entry) < 0) low = middle + 1;
    else high = middle;
  }
  return [...entries.slice(0, low), entry, ...entries.slice(low)];
}

/** The number of pending entries at one instant. */
export function countScheduleEntriesAt(
  entries: readonly ScheduleEntry[],
  instant: Instant,
): number {
  return entries.reduce((count, entry) => (entry.instant === instant ? count + 1 : count), 0);
}

/** The pending entry of an event, if it has one active revision. */
export function findScheduleEntry(
  entries: readonly ScheduleEntry[],
  eventId: VillageFactId,
): ScheduleEntry | undefined {
  return entries.find((entry) => entry.eventId === eventId);
}

/** The cancellation marker of an event, if its latest revision was cancelled. */
export function findScheduleCancellation(
  cancelled: readonly CancelledSchedule[],
  eventId: VillageFactId,
): CancelledSchedule | undefined {
  return cancelled.find((marker) => marker.eventId === eventId);
}

/** Adds or replaces the cancellation marker of one event, sorted by event id. */
export function addScheduleCancellation(
  cancelled: readonly CancelledSchedule[],
  marker: CancelledSchedule,
): readonly CancelledSchedule[] {
  const others = cancelled.filter((current) => current.eventId !== marker.eventId);
  return [...others, marker].sort((first, second) => compareIds(first.eventId, second.eventId));
}

/**
 * Schedules a new event with revision 1 at wave 0. The event id must be absent
 * from the pending entries and from the cancellation markers; the per-instant
 * limit is checked before the entry is created.
 */
export function scheduleEvent(
  agenda: ScheduleAgenda,
  request: ScheduleRequest,
  limits: ScheduleLimits = DEFAULT_SCHEDULE_LIMITS,
): Result<{ readonly agenda: ScheduleAgenda; readonly entry: ScheduleEntry }, ScheduleError> {
  if (!isValidEventId(request.eventId)) {
    return failure("INVALID_EVENT_ID", { eventId: request.eventId });
  }
  if (!isValidInstant(request.instant)) {
    return failure("INVALID_INSTANT", { instant: request.instant });
  }
  if (!isValidPhase(request.phase)) return failure("INVALID_PHASE");
  const existing =
    findScheduleEntry(agenda.entries, request.eventId) ??
    findScheduleCancellation(agenda.cancelled, request.eventId);
  if (existing !== undefined) return failure("EVENT_EXISTS", { eventId: request.eventId });
  if (countScheduleEntriesAt(agenda.entries, request.instant) >= limits.maxEventsPerInstant) {
    return failure("EVENT_LIMIT", { instant: request.instant });
  }
  const entry: ScheduleEntry = {
    eventId: request.eventId,
    revision: 1,
    instant: request.instant,
    wave: 0,
    phase: request.phase,
    cause: null,
  };
  return ok({
    agenda: {
      entries: insertScheduleEntry(agenda.entries, entry),
      cancelled: agenda.cancelled,
    },
    entry,
  });
}

function invalidReschedule(request: RescheduleRequest): Err<ScheduleError> | null {
  if (!isValidEventId(request.eventId)) {
    return failure("INVALID_EVENT_ID", { eventId: request.eventId });
  }
  if (!isValidRevision(request.expectedRevision)) {
    return failure("INVALID_REVISION", { eventId: request.eventId });
  }
  if (!isValidInstant(request.instant)) {
    return failure("INVALID_INSTANT", { instant: request.instant });
  }
  if (!isValidPhase(request.phase)) return failure("INVALID_PHASE");
  return null;
}

function missingReschedule(agenda: ScheduleAgenda, eventId: VillageFactId): Err<ScheduleError> {
  const marker = findScheduleCancellation(agenda.cancelled, eventId);
  if (marker !== undefined) {
    return failure("EVENT_CANCELLED", { eventId, previousRevision: marker.revision });
  }
  return failure("UNKNOWN_EVENT", { eventId });
}

function rescheduleActive(
  agenda: ScheduleAgenda,
  request: RescheduleRequest,
  active: ScheduleEntry,
  limits: ScheduleLimits,
): Result<{ readonly agenda: ScheduleAgenda; readonly entry: ScheduleEntry }, ScheduleError> {
  const entries = agenda.entries.filter((entry) => entry.eventId !== request.eventId);
  if (countScheduleEntriesAt(entries, request.instant) >= limits.maxEventsPerInstant) {
    return failure("EVENT_LIMIT", { instant: request.instant });
  }
  const entry: ScheduleEntry = {
    eventId: request.eventId,
    revision: active.revision + 1,
    instant: request.instant,
    wave: request.instant === active.instant ? active.wave : 0,
    phase: request.phase,
    cause: active.cause,
  };
  return ok({
    agenda: { entries: insertScheduleEntry(entries, entry), cancelled: agenda.cancelled },
    entry,
  });
}

/**
 * Reschedules an event, incrementing its revision and removing the old entry
 * from the queue. The expected revision must match the active one; cancelling
 * first ends the event and requires a new event id.
 */
export function rescheduleEvent(
  agenda: ScheduleAgenda,
  request: RescheduleRequest,
  limits: ScheduleLimits = DEFAULT_SCHEDULE_LIMITS,
): Result<{ readonly agenda: ScheduleAgenda; readonly entry: ScheduleEntry }, ScheduleError> {
  const invalid = invalidReschedule(request);
  if (invalid !== null) return invalid;
  const active = findScheduleEntry(agenda.entries, request.eventId);
  if (active === undefined) return missingReschedule(agenda, request.eventId);
  if (active.revision !== request.expectedRevision) {
    return failure("STALE_REVISION", {
      eventId: request.eventId,
      previousRevision: active.revision,
    });
  }
  if (active.revision >= MAX_EVENT_REVISION) {
    return failure("REVISION_EXHAUSTED", {
      eventId: request.eventId,
      previousRevision: active.revision,
    });
  }
  return rescheduleActive(agenda, request, active, limits);
}

/**
 * Cancels a pending event. Cancelling the same revision twice returns the same
 * agenda with ALREADY_CANCELLED; a stale revision changes nothing and returns
 * STALE. An event id never seen is UNKNOWN_EVENT.
 */
export function cancelEvent(
  agenda: ScheduleAgenda,
  request: CancelRequest,
): Result<{ readonly agenda: ScheduleAgenda; readonly outcome: CancelOutcome }, ScheduleError> {
  if (!isValidEventId(request.eventId)) {
    return failure("INVALID_EVENT_ID", { eventId: request.eventId });
  }
  if (!isValidRevision(request.expectedRevision)) {
    return failure("INVALID_REVISION", { eventId: request.eventId });
  }
  const active = findScheduleEntry(agenda.entries, request.eventId);
  if (active !== undefined) {
    if (active.revision !== request.expectedRevision) return ok({ agenda, outcome: "STALE" });
    return ok({
      agenda: {
        entries: agenda.entries.filter((entry) => entry.eventId !== request.eventId),
        cancelled: addScheduleCancellation(agenda.cancelled, {
          eventId: request.eventId,
          revision: request.expectedRevision,
        }),
      },
      outcome: "CANCELLED",
    });
  }
  const marker = findScheduleCancellation(agenda.cancelled, request.eventId);
  if (marker === undefined) return failure("UNKNOWN_EVENT", { eventId: request.eventId });
  if (marker.revision === request.expectedRevision)
    return ok({ agenda, outcome: "ALREADY_CANCELLED" });
  return ok({ agenda, outcome: "STALE" });
}

/** The next entry in canonical order, or null when the agenda has no pending work. */
export function nextEntry(agenda: ScheduleAgenda): ScheduleEntry | null {
  return agenda.entries[0] ?? null;
}
