/**
 * Meeting rules of the visits check (ADR 0042, LAR-02): common place for the
 * whole attention set, continuous presence over the meeting window and no
 * overlapping meetings for one resident.
 */
import { placeExists, residentExists } from "./foundation-shared.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { ResidentId } from "./ids.ts";
import { presenceCovers } from "./visits-query.ts";
import { commonAllowedPlaces, uniqueResidents, visitsFailure } from "./visits-common.ts";
import type { MeetingEvent, VillageVisits, VisitsError } from "./visits-types.ts";

export function meetingTargetFailure(
  foundation: VillageFoundation,
  meeting: MeetingEvent,
): VisitsError | null {
  if (!placeExists(foundation, meeting.place)) {
    return visitsFailure("UNKNOWN_PLACE", { place: meeting.place, eventId: meeting.eventId });
  }
  for (const resident of meeting.attention) {
    if (!residentExists(foundation, resident)) {
      return visitsFailure("UNKNOWN_RESIDENT", { resident, eventId: meeting.eventId });
    }
  }
  return null;
}

function meetingPlaceFailure(
  foundation: VillageFoundation,
  meeting: MeetingEvent,
): VisitsError | null {
  const common = commonAllowedPlaces(foundation, meeting.attention);
  if (!common.some((place) => place.id === meeting.place)) {
    return visitsFailure("NO_COMMON_PLACE", {
      place: meeting.place,
      eventId: meeting.eventId,
    });
  }
  return null;
}

function meetingPresenceFailure(
  foundation: VillageFoundation,
  visits: VillageVisits,
  meeting: MeetingEvent,
): VisitsError | null {
  const missing = meeting.attention.find(
    (resident) => !presenceCovers(foundation, visits, resident, meeting),
  );
  if (missing === undefined) return null;
  return visitsFailure("NOT_PRESENT", {
    resident: missing,
    place: meeting.place,
    from: meeting.from,
    until: meeting.until,
    eventId: meeting.eventId,
  });
}

/** Checks one meeting and returns its first failure, if any. */
export function meetingFailure(
  foundation: VillageFoundation,
  visits: VillageVisits,
  meeting: MeetingEvent,
): VisitsError | null {
  const target = meetingTargetFailure(foundation, meeting);
  if (target !== null) return target;
  const place = meetingPlaceFailure(foundation, meeting);
  if (place !== null) return place;
  return meetingPresenceFailure(foundation, visits, meeting);
}

function attendedMeetings(visits: VillageVisits, resident: ResidentId): readonly MeetingEvent[] {
  return visits.meetings.filter((meeting) => meeting.attention.includes(resident));
}

function meetingConflictForResident(
  visits: VillageVisits,
  resident: ResidentId,
): VisitsError | null {
  let previous: MeetingEvent | null = null;
  for (const meeting of attendedMeetings(visits, resident)) {
    if (previous !== null && meeting.from < previous.until) {
      return visitsFailure("MEETING_CONFLICT", {
        resident,
        eventId: meeting.eventId,
        conflictingEvent: previous.eventId,
        from: meeting.from,
        until: meeting.until,
      });
    }
    previous = meeting;
  }
  return null;
}

/** Refuses two meetings attended by the same resident in overlapping intervals. */
export function meetingConflictFailure(visits: VillageVisits): VisitsError | null {
  const residents = uniqueResidents(visits.meetings.flatMap((meeting) => [...meeting.attention]));
  for (const resident of residents) {
    const conflict = meetingConflictForResident(visits, resident);
    if (conflict !== null) return conflict;
  }
  return null;
}
