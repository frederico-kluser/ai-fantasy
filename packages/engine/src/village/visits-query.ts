/**
 * Read queries over a validated visits state (ADR 0042, LAR-02): the presence
 * index, one resident's agenda, moves and meetings, and the common place and
 * time options of a group. Presence is the union of the foundation's initial
 * occupancy and the planned stays; a resident in transit is present nowhere.
 */
import { compareIds } from "../domain/ids.ts";
import { itemAt } from "../domain/lookup.ts";
import type { Instant } from "./calendar.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { ResidentId, VillagePlaceId } from "./ids.ts";
import {
  compareMeetingOptions,
  comparePresenceIntervals,
  commonAllowedPlaces,
  uniqueResidents,
  validInterval,
} from "./visits-common.ts";
import type {
  AgendaStay,
  MeetingEvent,
  MeetingOption,
  MeetingWindow,
  MoveEvent,
  PresenceInterval,
  VillageVisits,
} from "./visits-types.ts";

interface Span {
  readonly from: number;
  readonly until: number;
}

/** Union of the initial occupancy and the planned stays, in canonical order. */
export function presenceIndex(
  foundation: VillageFoundation,
  visits: VillageVisits,
): readonly PresenceInterval[] {
  const intervals: PresenceInterval[] = [];
  for (const place of foundation.places) {
    for (const occupancy of place.occupancy) {
      intervals.push({
        resident: occupancy.resident,
        place: place.id,
        from: occupancy.from,
        until: occupancy.until,
      });
    }
  }
  for (const stay of visits.stays) {
    intervals.push({
      resident: stay.resident,
      place: stay.place,
      from: stay.from,
      until: stay.until,
    });
  }
  return intervals.sort(comparePresenceIntervals);
}

/** The presence interval of one resident at an instant, or null when absent. */
export function presenceOfResidentAt(
  foundation: VillageFoundation,
  visits: VillageVisits,
  resident: ResidentId,
  at: Instant,
): PresenceInterval | null {
  const found = presenceIndex(foundation, visits).find(
    (interval) => interval.resident === resident && interval.from <= at && at < interval.until,
  );
  return found ?? null;
}

/** Residents present at a place at an instant, in ascending id order. */
export function presentResidentsAtPlace(
  foundation: VillageFoundation,
  visits: VillageVisits,
  place: VillagePlaceId,
  at: Instant,
): readonly ResidentId[] {
  return presenceIndex(foundation, visits)
    .filter((interval) => interval.place === place && interval.from <= at && at < interval.until)
    .map((interval) => interval.resident)
    .sort(compareIds);
}

/** One resident's planned stays, in canonical order. */
export function agendaOfResident(
  visits: VillageVisits,
  resident: ResidentId,
): readonly AgendaStay[] {
  return visits.stays.filter((stay) => stay.resident === resident);
}

/** One resident's moves, in canonical order. */
export function movesOfResident(visits: VillageVisits, resident: ResidentId): readonly MoveEvent[] {
  return visits.moves.filter((move) => move.resident === resident);
}

/** One resident's meetings, in canonical order. */
export function meetingsOfResident(
  visits: VillageVisits,
  resident: ResidentId,
): readonly MeetingEvent[] {
  return visits.meetings.filter((meeting) => meeting.attention.includes(resident));
}

/**
 * Whether the resident is continuously present at the place over the whole
 * window. Adjacent presence intervals at the same place are joined.
 */
export function presenceCovers(
  foundation: VillageFoundation,
  visits: VillageVisits,
  resident: ResidentId,
  window: { readonly place: VillagePlaceId; readonly from: Instant; readonly until: Instant },
): boolean {
  let cursor = window.from;
  const intervals = presenceIndex(foundation, visits).filter(
    (interval) =>
      interval.resident === resident &&
      interval.place === window.place &&
      interval.until > window.from &&
      interval.from < window.until,
  );
  for (const interval of intervals) {
    if (interval.from > cursor) return false;
    if (interval.until > cursor) cursor = interval.until;
    if (cursor >= window.until) return true;
  }
  return false;
}

function spansOfResident(
  index: readonly PresenceInterval[],
  resident: ResidentId,
  place: VillagePlaceId,
): readonly Span[] {
  return index
    .filter((interval) => interval.resident === resident && interval.place === place)
    .map((interval) => ({ from: interval.from, until: interval.until }));
}

function intersectSpans(first: readonly Span[], second: readonly Span[]): readonly Span[] {
  const result: Span[] = [];
  for (const left of first) {
    for (const right of second) {
      const from = Math.max(left.from, right.from);
      const until = Math.min(left.until, right.until);
      if (from < until) result.push({ from, until });
    }
  }
  return result;
}

function commonSpansAtPlace(
  index: readonly PresenceInterval[],
  participants: readonly ResidentId[],
  place: VillagePlaceId,
): readonly Span[] {
  let spans = spansOfResident(index, itemAt(participants, 0), place);
  for (const resident of participants.slice(1)) {
    spans = intersectSpans(spans, spansOfResident(index, resident, place));
  }
  return spans;
}

function appendClippedOptions(
  options: MeetingOption[],
  place: VillagePlaceId,
  spans: readonly Span[],
  bounds: Span,
): void {
  for (const span of spans) {
    const from = Math.max(span.from, bounds.from);
    const until = Math.min(span.until, bounds.until);
    if (from < until) {
      options.push({ place, from: from as Instant, until: until as Instant });
    }
  }
}

/**
 * Common time and place options for the whole group. A place enters only when
 * every resident may enter it; an option survives only when every resident is
 * already present there over the same interval. The optional window clips the
 * result; without it the campaign horizon from instant zero applies.
 */
export function commonMeetingOptions(
  foundation: VillageFoundation,
  visits: VillageVisits,
  residents: readonly ResidentId[],
  window?: MeetingWindow,
): readonly MeetingOption[] {
  if (window !== undefined && !validInterval(window.from, window.until)) return [];
  const participants = uniqueResidents(residents);
  if (participants.length === 0) return [];
  const bounds: Span = {
    from: window?.from ?? 0,
    until: window?.until ?? Number.MAX_SAFE_INTEGER,
  };
  const index = presenceIndex(foundation, visits);
  const options: MeetingOption[] = [];
  for (const place of commonAllowedPlaces(foundation, participants)) {
    const spans = commonSpansAtPlace(index, participants, place.id);
    appendClippedOptions(options, place.id, spans, bounds);
  }
  return options.sort(compareMeetingOptions);
}
