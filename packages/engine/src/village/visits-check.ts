/**
 * Semantic validation of a visits state (ADR 0042, LAR-02). The shape is
 * checked by the schema; here canonical order, unique event ids, entry
 * permission, capacity at every instant, continuous presence for meetings and
 * the single place of a resident are checked against the foundation. Every
 * failure is a typed value and leaves the state untouched.
 */
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import { checkVillageFoundation } from "./foundation-check.ts";
import { canEnterPlace } from "./foundation-query.ts";
import { placeExists, residentExists } from "./foundation-shared.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import {
  compareAgendaStays,
  compareMeetingEvents,
  compareMoveEvents,
  comparePresenceByResident,
  strictlySorted,
  validEventId,
  validInstant,
  validInterval,
  visitsFailure,
} from "./visits-common.ts";
import { meetingConflictFailure, meetingFailure } from "./visits-meeting-check.ts";
import { presenceIndex, presenceOfResidentAt } from "./visits-query.ts";
import {
  VISIT_ACTIVITIES,
  type AgendaStay,
  type MeetingEvent,
  type MoveEvent,
  type VillageVisits,
  type VisitsError,
} from "./visits-types.ts";

function instantOf(value: number): Instant {
  // The value is derived from a validated instant, never a fractional number.
  return value as Instant;
}

function eventIdsFailure(visits: VillageVisits): VisitsError | null {
  const eventIds = [
    ...visits.stays.map((stay) => stay.eventId),
    ...visits.moves.map((move) => move.eventId),
    ...visits.meetings.map((meeting) => meeting.eventId),
  ];
  const seen = new Set<number>();
  for (const eventId of eventIds) {
    if (!validEventId(eventId)) return visitsFailure("INVALID_EVENT_ID", { eventId });
    if (seen.has(eventId)) return visitsFailure("EVENT_EXISTS", { eventId });
    seen.add(eventId);
  }
  return null;
}

function stayBasicFailure(stay: AgendaStay): VisitsError | null {
  if (!validInterval(stay.from, stay.until)) {
    return visitsFailure("INVALID_INTERVAL", {
      eventId: stay.eventId,
      from: stay.from,
      until: stay.until,
    });
  }
  if (!VISIT_ACTIVITIES.includes(stay.activity)) {
    return visitsFailure("INVALID_ACTIVITY", { eventId: stay.eventId });
  }
  return null;
}

function moveBasicFailure(move: MoveEvent): VisitsError | null {
  const invalidTime =
    !validInstant(move.departAt) ||
    !Number.isSafeInteger(move.unavailableSeconds) ||
    move.unavailableSeconds < 0;
  if (invalidTime) {
    return visitsFailure("INVALID_MOVE", {
      eventId: move.eventId,
      departAt: move.departAt,
    });
  }
  const arriveAt = move.departAt + move.unavailableSeconds;
  if (!Number.isSafeInteger(arriveAt) || arriveAt !== move.arriveAt) {
    return visitsFailure("INVALID_MOVE", {
      eventId: move.eventId,
      departAt: move.departAt,
      arriveAt: move.arriveAt,
    });
  }
  if (move.fromPlace === move.toPlace) {
    return visitsFailure("INVALID_MOVE", {
      eventId: move.eventId,
      resident: move.resident,
    });
  }
  return null;
}

function attentionValid(attention: readonly number[]): boolean {
  if (attention.length === 0) return false;
  let previous = -1;
  for (const resident of attention) {
    if (!Number.isSafeInteger(resident) || resident < 0 || resident <= previous) return false;
    previous = resident;
  }
  return true;
}

function meetingBasicFailure(meeting: MeetingEvent): VisitsError | null {
  if (!validInterval(meeting.from, meeting.until)) {
    return visitsFailure("INVALID_INTERVAL", {
      eventId: meeting.eventId,
      from: meeting.from,
      until: meeting.until,
    });
  }
  if (!attentionValid(meeting.attention)) {
    return visitsFailure("INVALID_MEETING", {
      eventId: meeting.eventId,
      field: "attention",
    });
  }
  return null;
}

function orderFailure(visits: VillageVisits): VisitsError | null {
  if (!strictlySorted(visits.stays, compareAgendaStays)) {
    return visitsFailure("INVALID_VISITS", { field: "stays" });
  }
  if (!strictlySorted(visits.moves, compareMoveEvents)) {
    return visitsFailure("INVALID_VISITS", { field: "moves" });
  }
  if (!strictlySorted(visits.meetings, compareMeetingEvents)) {
    return visitsFailure("INVALID_VISITS", { field: "meetings" });
  }
  return null;
}

function basicFailure(visits: VillageVisits): VisitsError | null {
  const events = eventIdsFailure(visits);
  if (events !== null) return events;
  for (const stay of visits.stays) {
    const failure = stayBasicFailure(stay);
    if (failure !== null) return failure;
  }
  for (const move of visits.moves) {
    const failure = moveBasicFailure(move);
    if (failure !== null) return failure;
  }
  for (const meeting of visits.meetings) {
    const failure = meetingBasicFailure(meeting);
    if (failure !== null) return failure;
  }
  return orderFailure(visits);
}

function stayTargetFailure(foundation: VillageFoundation, stay: AgendaStay): VisitsError | null {
  if (!residentExists(foundation, stay.resident)) {
    return visitsFailure("UNKNOWN_RESIDENT", {
      resident: stay.resident,
      eventId: stay.eventId,
    });
  }
  if (!placeExists(foundation, stay.place)) {
    return visitsFailure("UNKNOWN_PLACE", {
      place: stay.place,
      eventId: stay.eventId,
    });
  }
  if (!canEnterPlace(foundation, stay.resident, stay.place)) {
    return visitsFailure("ENTRY_DENIED", {
      resident: stay.resident,
      place: stay.place,
      eventId: stay.eventId,
    });
  }
  return null;
}

function staysFailure(foundation: VillageFoundation, visits: VillageVisits): VisitsError | null {
  for (const stay of visits.stays) {
    const failure = stayTargetFailure(foundation, stay);
    if (failure !== null) return failure;
  }
  return null;
}

function presenceOverlapFailure(
  foundation: VillageFoundation,
  visits: VillageVisits,
): VisitsError | null {
  const intervals = [...presenceIndex(foundation, visits)].sort(comparePresenceByResident);
  let previous: (typeof intervals)[number] | null = null;
  for (const interval of intervals) {
    if (previous === null || previous.resident !== interval.resident) {
      previous = interval;
      continue;
    }
    if (interval.from < previous.until) {
      return visitsFailure("AGENDA_CONFLICT", {
        resident: interval.resident,
        place: interval.place,
        from: interval.from,
        until: interval.until,
      });
    }
    if (interval.until > previous.until) previous = interval;
  }
  return null;
}

function capacityFailure(foundation: VillageFoundation, visits: VillageVisits): VisitsError | null {
  const index = presenceIndex(foundation, visits);
  for (const place of foundation.places) {
    const intervals = index.filter((interval) => interval.place === place.id);
    for (const interval of intervals) {
      const count = intervals.filter(
        (other) => other.from <= interval.from && interval.from < other.until,
      ).length;
      if (count > place.capacity) {
        return visitsFailure("CAPACITY_EXCEEDED", {
          place: place.id,
          capacity: place.capacity,
          count,
        });
      }
    }
  }
  return null;
}

function moveTargetFailure(foundation: VillageFoundation, move: MoveEvent): VisitsError | null {
  if (!residentExists(foundation, move.resident)) {
    return visitsFailure("UNKNOWN_RESIDENT", {
      resident: move.resident,
      eventId: move.eventId,
    });
  }
  if (!placeExists(foundation, move.fromPlace)) {
    return visitsFailure("UNKNOWN_PLACE", { place: move.fromPlace, eventId: move.eventId });
  }
  if (!placeExists(foundation, move.toPlace)) {
    return visitsFailure("UNKNOWN_PLACE", { place: move.toPlace, eventId: move.eventId });
  }
  if (!canEnterPlace(foundation, move.resident, move.toPlace)) {
    return visitsFailure("ENTRY_DENIED", {
      resident: move.resident,
      place: move.toPlace,
      eventId: move.eventId,
    });
  }
  return null;
}

function transitStayFailure(visits: VillageVisits, move: MoveEvent): VisitsError | null {
  const conflict = visits.stays.find(
    (stay) =>
      stay.resident === move.resident && stay.from < move.arriveAt && move.departAt < stay.until,
  );
  if (conflict === undefined) return null;
  return visitsFailure("AGENDA_CONFLICT", {
    resident: move.resident,
    from: conflict.from,
    until: conflict.until,
    eventId: conflict.eventId,
    conflictingEvent: move.eventId,
  });
}

function moveEndpointFailure(
  foundation: VillageFoundation,
  visits: VillageVisits,
  move: MoveEvent,
): VisitsError | null {
  const origin = presenceOfResidentAt(
    foundation,
    visits,
    move.resident,
    instantOf(move.departAt - 1),
  );
  if (origin === null || origin.place !== move.fromPlace || origin.until !== move.departAt) {
    return visitsFailure("NOT_AT_ORIGIN", {
      resident: move.resident,
      place: move.fromPlace,
      departAt: move.departAt,
      eventId: move.eventId,
    });
  }
  const destination = presenceOfResidentAt(foundation, visits, move.resident, move.arriveAt);
  if (
    destination === null ||
    destination.place !== move.toPlace ||
    destination.from !== move.arriveAt
  ) {
    return visitsFailure("NO_DESTINATION_STAY", {
      resident: move.resident,
      place: move.toPlace,
      arriveAt: move.arriveAt,
      eventId: move.eventId,
    });
  }
  return null;
}

function movesFailure(foundation: VillageFoundation, visits: VillageVisits): VisitsError | null {
  let previous: MoveEvent | undefined;
  for (const move of visits.moves) {
    if (previous?.resident === move.resident && move.departAt < previous.arriveAt) {
      return visitsFailure("AGENDA_CONFLICT", {
        resident: move.resident,
        eventId: move.eventId,
        conflictingEvent: previous.eventId,
        departAt: move.departAt,
        arriveAt: move.arriveAt,
      });
    }
    previous = move;
    const target = moveTargetFailure(foundation, move);
    if (target !== null) return target;
    const transit = transitStayFailure(visits, move);
    if (transit !== null) return transit;
    const endpoints = moveEndpointFailure(foundation, visits, move);
    if (endpoints !== null) return endpoints;
  }
  return null;
}

function meetingsFailure(foundation: VillageFoundation, visits: VillageVisits): VisitsError | null {
  for (const meeting of visits.meetings) {
    const failure = meetingFailure(foundation, visits, meeting);
    if (failure !== null) return failure;
  }
  return null;
}

function semanticFailure(foundation: VillageFoundation, visits: VillageVisits): VisitsError | null {
  return (
    staysFailure(foundation, visits) ??
    presenceOverlapFailure(foundation, visits) ??
    capacityFailure(foundation, visits) ??
    movesFailure(foundation, visits) ??
    meetingsFailure(foundation, visits) ??
    meetingConflictFailure(visits)
  );
}

/**
 * Checks a visits state against the foundation: canonical order, unique event
 * ids, entry permission, valid capacity at every instant, move endpoints and
 * unavailability, continuous meeting presence and no overlapping meetings for
 * one resident. Returns the state unchanged on success.
 */
export function checkVillageVisits(
  foundation: VillageFoundation,
  visits: VillageVisits,
): Result<VillageVisits, VisitsError> {
  if (!checkVillageFoundation(foundation).ok) {
    return err(visitsFailure("INVALID_FOUNDATION"));
  }
  const basic = basicFailure(visits);
  if (basic !== null) return err(basic);
  const semantic = semanticFailure(foundation, visits);
  if (semantic !== null) return err(semantic);
  return ok(visits);
}
