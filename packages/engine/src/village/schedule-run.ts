/**
 * Pure processing of one instant of the village agenda (village.md §3.4,
 * ADR 0036, TEM-03). Each phase reads the pending entries taken for its
 * (instant, wave, phase) slot; an action becomes visible to the next phase or
 * wave, and a same-instant child always lands in the next causal wave. The
 * whole instant is a private working copy: success returns the new agenda and
 * the entries consumed in order, while an error returns the diagnostic and
 * never publishes partial state. Waves, events per instant and children per
 * event are bounded; a cycle returns its cause chain and the previous revision
 * instead of moving the event to a later second.
 */
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import type { VillageFactId } from "./ids.ts";
import {
  DEFAULT_SCHEDULE_LIMITS,
  MAX_EVENT_REVISION,
  SCHEDULE_PHASES,
  addScheduleCancellation,
  countScheduleEntriesAt,
  findScheduleCancellation,
  findScheduleEntry,
  insertScheduleEntry,
  isValidEventId,
  isValidInstant,
  isValidPhase,
  isValidRevision,
  scheduleFailure,
  type CancelledSchedule,
  type ScheduleAction,
  type ScheduleAgenda,
  type ScheduleCause,
  type ScheduleEntry,
  type ScheduleError,
  type ScheduleLimits,
  type SchedulePhase,
  type ScheduleRule,
  type ScheduleRun,
} from "./schedule.ts";

type ActionOf<K extends ScheduleAction["kind"]> = Extract<ScheduleAction, { readonly kind: K }>;

type ActionFields = {
  readonly eventId: VillageFactId;
  readonly instant: Instant;
  readonly phase: SchedulePhase;
};

interface WorkAgenda {
  entries: readonly ScheduleEntry[];
  cancelled: readonly CancelledSchedule[];
  consumed: Map<VillageFactId, ScheduleEntry>;
  history: ScheduleEntry[];
  processed: ScheduleEntry[];
  budget: number;
}

function matchesSlot(
  entry: ScheduleEntry,
  instant: Instant,
  wave: number,
  phase: ScheduleEntry["phase"],
): boolean {
  return entry.instant === instant && entry.wave === wave && entry.phase === phase;
}

function historyEntry(
  history: readonly ScheduleEntry[],
  cause: ScheduleCause,
): ScheduleEntry | undefined {
  return history.find(
    (entry) => entry.eventId === cause.eventId && entry.revision === cause.revision,
  );
}

/** The chain of causes from the root to `parent`, in causal order. */
function causeChain(work: WorkAgenda, parent: ScheduleEntry): readonly ScheduleCause[] {
  const chain: ScheduleCause[] = [];
  let current: ScheduleEntry | undefined = parent;
  while (current !== undefined) {
    chain.push({ eventId: current.eventId, revision: current.revision });
    const cause = current.cause;
    if (cause === null) break;
    current = historyEntry(work.history, cause);
  }
  return chain.reverse();
}

function existsInWork(work: WorkAgenda, eventId: VillageFactId): boolean {
  return (
    findScheduleEntry(work.entries, eventId) !== undefined ||
    findScheduleCancellation(work.cancelled, eventId) !== undefined ||
    work.consumed.get(eventId) !== undefined
  );
}

/** Reserves a slot in one instant, applying the per-instant budget. */
function reserveInstant(
  work: WorkAgenda,
  target: Instant,
  batchInstant: Instant,
  limits: ScheduleLimits,
): ScheduleError | null {
  if (target === batchInstant) {
    if (work.budget >= limits.maxEventsPerInstant) {
      return scheduleFailure("EVENT_LIMIT", { instant: target });
    }
    work.budget += 1;
    return null;
  }
  if (countScheduleEntriesAt(work.entries, target) >= limits.maxEventsPerInstant) {
    return scheduleFailure("EVENT_LIMIT", { instant: target });
  }
  return null;
}

function childWave(
  work: WorkAgenda,
  parent: ScheduleEntry,
  action: ActionOf<"SCHEDULE"> | ActionOf<"RESCHEDULE">,
  batchInstant: Instant,
  limits: ScheduleLimits,
): Result<number, ScheduleError> {
  if (action.instant < batchInstant) {
    return err(
      scheduleFailure("PAST_INSTANT", { eventId: action.eventId, instant: action.instant }),
    );
  }
  if (action.instant > batchInstant) return ok(0);
  const wave = parent.wave + 1;
  if (wave <= limits.maxCausalWave) return ok(wave);
  const previousRevision = action.kind === "RESCHEDULE" ? action.expectedRevision : undefined;
  return err(
    scheduleFailure("CASCADE_LIMIT", {
      eventId: action.eventId,
      instant: batchInstant,
      ...(previousRevision === undefined ? {} : { previousRevision }),
      chain: causeChain(work, parent),
    }),
  );
}

function invalidActionFields(action: ActionFields): ScheduleError | null {
  if (!isValidEventId(action.eventId)) {
    return scheduleFailure("INVALID_EVENT_ID", { eventId: action.eventId });
  }
  if (!isValidInstant(action.instant)) {
    return scheduleFailure("INVALID_INSTANT", { instant: action.instant });
  }
  if (!isValidPhase(action.phase)) return scheduleFailure("INVALID_PHASE");
  return null;
}

function invalidRescheduleAction(action: ActionOf<"RESCHEDULE">): ScheduleError | null {
  const fields = invalidActionFields(action);
  if (fields !== null) return fields;
  if (!isValidRevision(action.expectedRevision)) {
    return scheduleFailure("INVALID_REVISION", { eventId: action.eventId });
  }
  return null;
}

interface EntryFields {
  readonly eventId: VillageFactId;
  readonly revision: number;
  readonly instant: Instant;
  readonly wave: number;
  readonly phase: SchedulePhase;
  readonly parent: ScheduleEntry;
}

function entryFrom(fields: EntryFields): ScheduleEntry {
  return {
    eventId: fields.eventId,
    revision: fields.revision,
    instant: fields.instant,
    wave: fields.wave,
    phase: fields.phase,
    cause: { eventId: fields.parent.eventId, revision: fields.parent.revision },
  };
}

function applySchedule(
  work: WorkAgenda,
  parent: ScheduleEntry,
  action: ActionOf<"SCHEDULE">,
  batchInstant: Instant,
  limits: ScheduleLimits,
): ScheduleError | null {
  const fields = invalidActionFields(action);
  if (fields !== null) return fields;
  if (existsInWork(work, action.eventId)) {
    return scheduleFailure("EVENT_EXISTS", { eventId: action.eventId });
  }
  const wave = childWave(work, parent, action, batchInstant, limits);
  if (!wave.ok) return wave.error;
  const blocked = reserveInstant(work, action.instant, batchInstant, limits);
  if (blocked !== null) return blocked;
  const entry = entryFrom({
    eventId: action.eventId,
    revision: 1,
    instant: action.instant,
    wave: wave.value,
    phase: action.phase,
    parent,
  });
  work.entries = insertScheduleEntry(work.entries, entry);
  return null;
}

interface RescheduleSource {
  readonly active: ScheduleEntry | undefined;
  readonly current: ScheduleEntry;
}

function rescheduleSource(
  work: WorkAgenda,
  action: ActionOf<"RESCHEDULE">,
): Result<RescheduleSource, ScheduleError> {
  const active = findScheduleEntry(work.entries, action.eventId);
  const cancelled = findScheduleCancellation(work.cancelled, action.eventId);
  if (active === undefined && cancelled !== undefined) {
    return err(
      scheduleFailure("EVENT_CANCELLED", {
        eventId: action.eventId,
        previousRevision: cancelled.revision,
      }),
    );
  }
  const current = active ?? work.consumed.get(action.eventId);
  if (current === undefined) {
    return err(scheduleFailure("UNKNOWN_EVENT", { eventId: action.eventId }));
  }
  return ok({ active, current });
}

function revisionProblem(
  action: ActionOf<"RESCHEDULE">,
  current: ScheduleEntry,
): ScheduleError | null {
  if (action.expectedRevision !== current.revision) {
    return scheduleFailure("STALE_REVISION", {
      eventId: action.eventId,
      previousRevision: current.revision,
    });
  }
  if (current.revision >= MAX_EVENT_REVISION) {
    return scheduleFailure("REVISION_EXHAUSTED", {
      eventId: action.eventId,
      previousRevision: current.revision,
    });
  }
  return null;
}

function applyReschedule(
  work: WorkAgenda,
  parent: ScheduleEntry,
  action: ActionOf<"RESCHEDULE">,
  batchInstant: Instant,
  limits: ScheduleLimits,
): ScheduleError | null {
  const fields = invalidRescheduleAction(action);
  if (fields !== null) return fields;
  const source = rescheduleSource(work, action);
  if (!source.ok) return source.error;
  const { active, current } = source.value;
  const revision = revisionProblem(action, current);
  if (revision !== null) return revision;
  const wave = childWave(work, parent, action, batchInstant, limits);
  if (!wave.ok) return wave.error;
  if (active !== undefined) {
    work.entries = work.entries.filter((entry) => entry.eventId !== action.eventId);
  }
  const blocked = reserveInstant(work, action.instant, batchInstant, limits);
  if (blocked !== null) return blocked;
  const entry = entryFrom({
    eventId: action.eventId,
    revision: current.revision + 1,
    instant: action.instant,
    wave: wave.value,
    phase: action.phase,
    parent,
  });
  work.entries = insertScheduleEntry(work.entries, entry);
  return null;
}

function applyCancel(work: WorkAgenda, action: ActionOf<"CANCEL">): ScheduleError | null {
  if (!isValidEventId(action.eventId)) {
    return scheduleFailure("INVALID_EVENT_ID", { eventId: action.eventId });
  }
  if (!isValidRevision(action.expectedRevision)) {
    return scheduleFailure("INVALID_REVISION", { eventId: action.eventId });
  }
  const active = findScheduleEntry(work.entries, action.eventId);
  if (active !== undefined && active.revision === action.expectedRevision) {
    work.entries = work.entries.filter((entry) => entry.eventId !== action.eventId);
    work.cancelled = addScheduleCancellation(work.cancelled, {
      eventId: action.eventId,
      revision: action.expectedRevision,
    });
    return null;
  }
  if (findScheduleCancellation(work.cancelled, action.eventId) !== undefined) return null;
  if (work.consumed.get(action.eventId) !== undefined) return null;
  if (active !== undefined) return null;
  return scheduleFailure("UNKNOWN_EVENT", { eventId: action.eventId });
}

function applyAction(
  work: WorkAgenda,
  parent: ScheduleEntry,
  action: ScheduleAction,
  batchInstant: Instant,
  limits: ScheduleLimits,
): ScheduleError | null {
  if (action.kind === "SCHEDULE") {
    return applySchedule(work, parent, action, batchInstant, limits);
  }
  if (action.kind === "RESCHEDULE") {
    return applyReschedule(work, parent, action, batchInstant, limits);
  }
  return applyCancel(work, action);
}

function runDue(
  work: WorkAgenda,
  due: readonly ScheduleEntry[],
  rule: ScheduleRule,
  batchInstant: Instant,
  limits: ScheduleLimits,
): ScheduleError | null {
  for (const entry of due) {
    work.consumed.set(entry.eventId, entry);
    work.history.push(entry);
    const actions = rule(entry);
    if (actions.length > limits.maxChildrenPerEvent) {
      return scheduleFailure("CHILD_LIMIT", {
        eventId: entry.eventId,
        instant: batchInstant,
        chain: causeChain(work, entry),
      });
    }
    for (const action of actions) {
      const error = applyAction(work, entry, action, batchInstant, limits);
      if (error !== null) return error;
    }
    work.processed.push(entry);
  }
  return null;
}

function runWave(
  work: WorkAgenda,
  wave: number,
  rule: ScheduleRule,
  instant: Instant,
  limits: ScheduleLimits,
): ScheduleError | null {
  for (const phase of SCHEDULE_PHASES) {
    const due = work.entries.filter((entry) => matchesSlot(entry, instant, wave, phase));
    if (due.length === 0) continue;
    work.entries = work.entries.filter((entry) => !matchesSlot(entry, instant, wave, phase));
    for (const entry of due) work.consumed.set(entry.eventId, entry);
    const error = runDue(work, due, rule, instant, limits);
    if (error !== null) return error;
  }
  return null;
}

/**
 * Runs one instant: processes every entry at `instant` in canonical order and
 * applies the actions of each rule to the next wave or to a future second.
 * The input agenda is never mutated. A failure (limit, cycle, stale revision
 * or invalid action) returns its diagnostic and publishes nothing.
 */
export function runInstant(
  agenda: ScheduleAgenda,
  instant: Instant,
  rule: ScheduleRule,
  limits: ScheduleLimits = DEFAULT_SCHEDULE_LIMITS,
): Result<ScheduleRun, ScheduleError> {
  if (!isValidInstant(instant)) {
    return err(scheduleFailure("INVALID_INSTANT", { instant }));
  }
  if (agenda.entries.some((entry) => entry.instant < instant)) {
    return err(scheduleFailure("EARLIER_EVENT_PENDING", { instant }));
  }
  const work: WorkAgenda = {
    entries: agenda.entries,
    cancelled: agenda.cancelled,
    consumed: new Map(),
    history: [],
    processed: [],
    budget: countScheduleEntriesAt(agenda.entries, instant),
  };
  for (let wave = 0; wave <= limits.maxCausalWave; wave += 1) {
    if (!work.entries.some((entry) => entry.instant === instant && entry.wave >= wave)) break;
    const error = runWave(work, wave, rule, instant, limits);
    if (error !== null) return err(error);
  }
  return ok({
    agenda: { entries: work.entries, cancelled: work.cancelled },
    processed: work.processed,
  });
}
