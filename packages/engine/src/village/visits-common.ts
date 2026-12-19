/**
 * Small shared helpers of the visits contract (ADR 0042, LAR-02): typed
 * failures, canonical comparators and existence checks. Ordering never depends
 * on insertion order: every list has a total comparator and the state is
 * checked against it before any semantic rule runs.
 */
import { compareIds } from "../domain/ids.ts";
import { itemAt } from "../domain/lookup.ts";
import { canEnterPlace } from "./foundation-query.ts";
import type { VillageFoundation, VillagePlaceRecord } from "./foundation-types.ts";
import type { ResidentId } from "./ids.ts";
import type {
  AgendaStay,
  MeetingEvent,
  MeetingOption,
  MoveEvent,
  PresenceInterval,
  VillageVisits,
  VisitsError,
  VisitsErrorCode,
} from "./visits-types.ts";

/** Builds an expected visits failure without repeating the code field. */
export function visitsFailure(
  code: VisitsErrorCode,
  details: Omit<VisitsError, "code"> = {},
): VisitsError {
  return { code, ...details };
}

function compareNumbers(first: number, second: number): number {
  return first === second ? 0 : first < second ? -1 : 1;
}

/** Whether a value is a valid campaign instant (safe integer ≥ 0). */
export function validInstant(value: number): boolean {
  return Number.isSafeInteger(value) && value >= 0;
}

/** Whether an interval is valid: safe integers with `0 ≤ from < until`. */
export function validInterval(from: number, until: number): boolean {
  return validInstant(from) && validInstant(until) && from < until;
}

/** Whether a value is a stable event id (safe integer ≥ 0). */
export function validEventId(eventId: number): boolean {
  return Number.isSafeInteger(eventId) && eventId >= 0;
}

/** Canonical order of agenda stays: resident, start, end, event. */
export function compareAgendaStays(first: AgendaStay, second: AgendaStay): number {
  if (first.resident !== second.resident) return compareIds(first.resident, second.resident);
  if (first.from !== second.from) return compareNumbers(first.from, second.from);
  if (first.until !== second.until) return compareNumbers(first.until, second.until);
  return compareIds(first.eventId, second.eventId);
}

/** Canonical order of moves: resident, departure, arrival, event. */
export function compareMoveEvents(first: MoveEvent, second: MoveEvent): number {
  if (first.resident !== second.resident) return compareIds(first.resident, second.resident);
  if (first.departAt !== second.departAt) return compareNumbers(first.departAt, second.departAt);
  if (first.arriveAt !== second.arriveAt) return compareNumbers(first.arriveAt, second.arriveAt);
  return compareIds(first.eventId, second.eventId);
}

/** Canonical order of meetings: start, end, place, event. */
export function compareMeetingEvents(first: MeetingEvent, second: MeetingEvent): number {
  if (first.from !== second.from) return compareNumbers(first.from, second.from);
  if (first.until !== second.until) return compareNumbers(first.until, second.until);
  if (first.place !== second.place) return compareIds(first.place, second.place);
  return compareIds(first.eventId, second.eventId);
}

/** Canonical order of presence intervals: start, place, resident, end. */
export function comparePresenceIntervals(
  first: PresenceInterval,
  second: PresenceInterval,
): number {
  if (first.from !== second.from) return compareNumbers(first.from, second.from);
  if (first.place !== second.place) return compareIds(first.place, second.place);
  if (first.resident !== second.resident) return compareIds(first.resident, second.resident);
  return compareNumbers(first.until, second.until);
}

/** Order of presence intervals grouped by resident: resident, start, end, place. */
export function comparePresenceByResident(
  first: PresenceInterval,
  second: PresenceInterval,
): number {
  if (first.resident !== second.resident) return compareIds(first.resident, second.resident);
  if (first.from !== second.from) return compareNumbers(first.from, second.from);
  if (first.until !== second.until) return compareNumbers(first.until, second.until);
  return compareIds(first.place, second.place);
}

/** Canonical order of common meeting options: start, place, end. */
export function compareMeetingOptions(first: MeetingOption, second: MeetingOption): number {
  if (first.from !== second.from) return compareNumbers(first.from, second.from);
  if (first.place !== second.place) return compareIds(first.place, second.place);
  return compareNumbers(first.until, second.until);
}

/** Whether a list is strictly increasing under its canonical comparator. */
export function strictlySorted<T>(
  values: readonly T[],
  compare: (first: T, second: T) => number,
): boolean {
  for (let index = 1; index < values.length; index += 1) {
    if (compare(itemAt(values, index - 1), itemAt(values, index)) >= 0) return false;
  }
  return true;
}

/** Returns a copy of the state with every list in canonical order. */
export function sortVisits(visits: VillageVisits): VillageVisits {
  const meetings = visits.meetings
    .map((meeting) => ({
      ...meeting,
      attention: [...meeting.attention].sort(compareIds),
    }))
    .sort(compareMeetingEvents);
  return {
    ...visits,
    stays: [...visits.stays].sort(compareAgendaStays),
    moves: [...visits.moves].sort(compareMoveEvents),
    meetings,
  };
}

/** Places every resident of the group may enter, in place id order. */
export function commonAllowedPlaces(
  foundation: VillageFoundation,
  residents: readonly ResidentId[],
): readonly VillagePlaceRecord[] {
  if (residents.length === 0) return [];
  return foundation.places.filter((place) =>
    residents.every((resident) => canEnterPlace(foundation, resident, place.id)),
  );
}

/** Orders a list of residents without repetition. */
export function uniqueResidents(residents: readonly ResidentId[]): readonly ResidentId[] {
  return [...new Set(residents)].sort(compareIds);
}
