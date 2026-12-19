/**
 * Synthetic schedules, rules and unwrap helpers for the village agenda tests
 * (TEM-03). Every value is synthetic; the rules exercise the public protocol
 * without a clock, randomness, network or model.
 */
import type { Result } from "../../src/domain/result.ts";
import {
  DEFAULT_SCHEDULE_LIMITS,
  cancelEvent,
  rescheduleEvent,
  scheduleEvent,
  type CancelOutcome,
  type ScheduleAction,
  type ScheduleAgenda,
  type ScheduleEntry,
  type ScheduleLimits,
  type SchedulePhase,
  type ScheduleRule,
  type ScheduleRun,
} from "../../src/village/schedule.ts";
import { runInstant } from "../../src/village/schedule-run.ts";
import type { VillageFactId } from "../../src/village/ids.ts";
import { instant, value } from "./village.ts";

/** A fixture fact id; campaign ids are safe integers ≥ 0. */
export function factId(value: number): VillageFactId {
  // The brand is earned by the fixture: the id is a small non-negative integer.
  return value as VillageFactId;
}

/** One schedule request used to build agendas in different insertion orders. */
export interface ScheduleSpec {
  readonly eventId: number;
  readonly at: number;
  readonly phase: SchedulePhase;
}

export function schedule(
  agenda: ScheduleAgenda,
  eventId: number,
  at: number,
  phase: SchedulePhase,
  limits: ScheduleLimits = DEFAULT_SCHEDULE_LIMITS,
): { readonly agenda: ScheduleAgenda; readonly entry: ScheduleEntry } {
  return value(
    scheduleEvent(agenda, { eventId: factId(eventId), instant: instant(at), phase }, limits),
  );
}

export function scheduleAll(
  agenda: ScheduleAgenda,
  specs: readonly ScheduleSpec[],
): ScheduleAgenda {
  return specs.reduce(
    (current, spec) => schedule(current, spec.eventId, spec.at, spec.phase).agenda,
    agenda,
  );
}

export function reschedule(
  agenda: ScheduleAgenda,
  eventId: number,
  expectedRevision: number,
  at: number,
  phase: SchedulePhase,
): { readonly agenda: ScheduleAgenda; readonly entry: ScheduleEntry } {
  return value(
    rescheduleEvent(agenda, {
      eventId: factId(eventId),
      expectedRevision,
      instant: instant(at),
      phase,
    }),
  );
}

export function cancel(
  agenda: ScheduleAgenda,
  eventId: number,
  expectedRevision: number,
): { readonly agenda: ScheduleAgenda; readonly outcome: CancelOutcome } {
  return value(cancelEvent(agenda, { eventId: factId(eventId), expectedRevision }));
}

export function run(
  agenda: ScheduleAgenda,
  at: number,
  rule: ScheduleRule,
  limits: ScheduleLimits = DEFAULT_SCHEDULE_LIMITS,
): ScheduleRun {
  return value(runInstant(agenda, instant(at), rule, limits));
}

/** Unwraps the error of a failed result; a success is a broken fixture. */
export function failure<T, E>(result: Result<T, E>): E {
  if (result.ok) throw new Error("expected a failure");
  return result.error;
}

export function processedKeys(processed: readonly ScheduleEntry[]): readonly string[] {
  return processed.map((entry) => `${entry.eventId}:${entry.revision}`);
}

export function noChildren(): readonly ScheduleAction[] {
  return [];
}

export function selfRescheduleAction(entry: ScheduleEntry): ScheduleAction {
  return {
    kind: "RESCHEDULE",
    eventId: entry.eventId,
    expectedRevision: entry.revision,
    instant: entry.instant,
    phase: entry.phase,
  };
}

/** Reschedules itself at the same instant only while it is at revision 1. */
export function rescheduleSelfOnce(entry: ScheduleEntry): readonly ScheduleAction[] {
  return entry.revision === 1 ? [selfRescheduleAction(entry)] : [];
}

/** Reschedules itself at the same instant on every wave: an instant cycle. */
export function rescheduleSelfForever(entry: ScheduleEntry): readonly ScheduleAction[] {
  return [selfRescheduleAction(entry)];
}

/**
 * On the first cause-free wave schedules a future child and then reschedules
 * itself forever; used to prove that a failed cascade publishes nothing.
 */
export function scheduleFutureThenCycle(
  futureId: number,
  futureAt: number,
  phase: SchedulePhase,
): ScheduleRule {
  return (entry) => {
    const child: ScheduleAction = {
      kind: "SCHEDULE",
      eventId: factId(futureId),
      instant: instant(futureAt),
      phase,
    };
    return entry.cause === null
      ? [child, selfRescheduleAction(entry)]
      : [selfRescheduleAction(entry)];
  };
}

/** Schedules a same-instant child only from the given parent event. */
export function scheduleChildFrom(
  parentId: number,
  childId: number,
  phase: SchedulePhase,
): ScheduleRule {
  return (entry) =>
    entry.eventId === factId(parentId)
      ? [
          {
            kind: "SCHEDULE",
            eventId: factId(childId),
            instant: entry.instant,
            phase,
          },
        ]
      : [];
}

/** Schedules every child at the current entry's instant and phase. */
export function scheduleChildren(childIds: readonly number[]): ScheduleRule {
  return (entry) =>
    childIds.map((childId) => ({
      kind: "SCHEDULE",
      eventId: factId(childId),
      instant: entry.instant,
      phase: entry.phase,
    }));
}
