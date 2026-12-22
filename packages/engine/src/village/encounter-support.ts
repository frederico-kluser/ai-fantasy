/**
 * Shared checks of the embedded encounter contract (ADR 0046, LAR-03): safe
 * instant arithmetic, the format version probe, external event equality and
 * the canonical list of still-fresh external events.
 */
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import {
  ENCOUNTER_FORMAT_VERSION,
  type EncounterError,
  type EncounterExternalEvent,
  type EncounterState,
} from "./encounter-types.ts";

/** Adds seconds to an instant; an unsafe sum is a programming error. */
export function plusInstant(instant: Instant, seconds: number): Instant {
  const sum = instant + seconds;
  if (!Number.isSafeInteger(sum)) {
    throw new RangeError("encounter instant overflow");
  }
  return sum as Instant;
}

/** Refuses a continuation whose format version is not this contract's. */
export function versionError(encounter: { readonly formatVersion: number }): EncounterError | null {
  return encounter.formatVersion === ENCOUNTER_FORMAT_VERSION
    ? null
    : { code: "UNSUPPORTED_ENCOUNTER_VERSION" };
}

/** Whether two external events carry the same id, kind and content. */
export function sameEvent(first: EncounterExternalEvent, second: EncounterExternalEvent): boolean {
  if (
    first.kind !== second.kind ||
    first.eventId !== second.eventId ||
    first.instant !== second.instant
  ) {
    return false;
  }
  if (first.kind === "CHARGE" && second.kind === "CHARGE") {
    return first.resident === second.resident && first.amount === second.amount;
  }
  if (first.kind === "ARRIVAL" && second.kind === "ARRIVAL") {
    return first.resident === second.resident;
  }
  return first.kind === "URGENCY" && second.kind === "URGENCY";
}

/**
 * Sorts the incoming events by instant and id, drops repeats of events already
 * applied with the same content and refuses a conflicting repeat or a past
 * event. The result is the list of events still fresh for this continuation.
 */
export function freshEvents(
  encounter: EncounterState,
  events: readonly EncounterExternalEvent[],
): Result<readonly EncounterExternalEvent[], EncounterError> {
  const sorted = [...events].sort(
    (first, second) => first.instant - second.instant || first.eventId - second.eventId,
  );
  const seen = new Map<number, EncounterExternalEvent>();
  const fresh: EncounterExternalEvent[] = [];
  for (const event of sorted) {
    const existing =
      encounter.applied.find((entry) => entry.eventId === event.eventId) ?? seen.get(event.eventId);
    if (existing !== undefined) {
      if (!sameEvent(existing, event)) {
        return err({ code: "EVENT_CONFLICT", eventId: event.eventId });
      }
      continue;
    }
    if (event.instant < encounter.instant) {
      return err({ code: "PAST_EVENT", eventId: event.eventId, instant: event.instant });
    }
    seen.set(event.eventId, event);
    fresh.push(event);
  }
  return ok(fresh);
}
