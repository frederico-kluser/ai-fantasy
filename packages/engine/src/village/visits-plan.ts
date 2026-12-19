/**
 * Planning operations of the visits contract (ADR 0042, LAR-02). A stay, a
 * move or a meeting is added to a canonical copy and the complete state is
 * checked against the foundation again; a refused request leaves the input
 * state untouched. Entry authorization, presence and attention remain
 * separate checks over the same foundation.
 */
import { compareIds } from "../domain/ids.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import { checkVillageVisits } from "./visits-check.ts";
import { sortVisits, validEventId, validInstant, visitsFailure } from "./visits-common.ts";
import {
  VISITS_FORMAT_VERSION,
  type AgendaStay,
  type AgendaStayRequest,
  type MeetingEvent,
  type MeetingRequest,
  type MoveEvent,
  type MoveRequest,
  type VillageVisits,
  type VisitsError,
} from "./visits-types.ts";

/** An empty visits state before any stay, move or meeting. */
export function emptyVillageVisits(): VillageVisits {
  return {
    formatVersion: VISITS_FORMAT_VERSION,
    stays: [],
    moves: [],
    meetings: [],
  };
}

function invalidEventFailure(eventId: number): Result<never, VisitsError> {
  return err(visitsFailure("INVALID_EVENT_ID", { eventId }));
}

/**
 * Plans one stay of a resident at a place. The stay must pass entry
 * authorization, capacity at every instant and the absence of another
 * presence or meeting of the resident in the same interval.
 */
export function planStay(
  foundation: VillageFoundation,
  visits: VillageVisits,
  request: AgendaStayRequest,
): Result<{ readonly visits: VillageVisits; readonly stay: AgendaStay }, VisitsError> {
  if (!validEventId(request.eventId)) return invalidEventFailure(request.eventId);
  const current = checkVillageVisits(foundation, visits);
  if (!current.ok) return current;
  const stay: AgendaStay = {
    eventId: request.eventId,
    resident: request.resident,
    place: request.place,
    activity: request.activity,
    from: request.from,
    until: request.until,
  };
  const candidate = sortVisits({
    ...current.value,
    stays: [...current.value.stays, stay],
  });
  const checked = checkVillageVisits(foundation, candidate);
  if (!checked.ok) return checked;
  return ok({ visits: checked.value, stay });
}

function buildMove(request: MoveRequest): Result<MoveEvent, VisitsError> {
  if (!validEventId(request.eventId)) return invalidEventFailure(request.eventId);
  const invalidTime =
    !validInstant(request.departAt) ||
    !Number.isSafeInteger(request.unavailableSeconds) ||
    request.unavailableSeconds < 0;
  if (invalidTime) {
    return err(
      visitsFailure("INVALID_MOVE", {
        eventId: request.eventId,
        departAt: request.departAt,
      }),
    );
  }
  const arriveAt = request.departAt + request.unavailableSeconds;
  if (!Number.isSafeInteger(arriveAt)) {
    return err(
      visitsFailure("INVALID_MOVE", { eventId: request.eventId, departAt: request.departAt }),
    );
  }
  return ok({
    eventId: request.eventId,
    resident: request.resident,
    fromPlace: request.fromPlace,
    toPlace: request.toPlace,
    departAt: request.departAt,
    unavailableSeconds: request.unavailableSeconds,
    // The sum was checked as a safe integer, so the brand only records it.
    arriveAt: arriveAt as Instant,
  });
}

/**
 * Plans one logical move from an origin presence ending at `departAt` to a
 * destination stay starting at `arriveAt = departAt + unavailableSeconds`.
 * During the unavailability interval the resident is present nowhere.
 */
export function planMove(
  foundation: VillageFoundation,
  visits: VillageVisits,
  request: MoveRequest,
): Result<{ readonly visits: VillageVisits; readonly move: MoveEvent }, VisitsError> {
  const move = buildMove(request);
  if (!move.ok) return move;
  const current = checkVillageVisits(foundation, visits);
  if (!current.ok) return current;
  const candidate = sortVisits({
    ...current.value,
    moves: [...current.value.moves, move.value],
  });
  const checked = checkVillageVisits(foundation, candidate);
  if (!checked.ok) return checked;
  return ok({ visits: checked.value, move: move.value });
}

/**
 * Plans one meeting over an explicit attention set. Every resident in the
 * attention set must be authorized at the place and present there over the
 * whole interval; the group must share the place and time, and no resident
 * may already attend an overlapping meeting.
 */
export function planMeeting(
  foundation: VillageFoundation,
  visits: VillageVisits,
  request: MeetingRequest,
): Result<{ readonly visits: VillageVisits; readonly meeting: MeetingEvent }, VisitsError> {
  if (!validEventId(request.eventId)) return invalidEventFailure(request.eventId);
  const current = checkVillageVisits(foundation, visits);
  if (!current.ok) return current;
  const meeting: MeetingEvent = {
    eventId: request.eventId,
    place: request.place,
    from: request.from,
    until: request.until,
    attention: [...request.attention].sort(compareIds),
  };
  const candidate = sortVisits({
    ...current.value,
    meetings: [...current.value.meetings, meeting],
  });
  const checked = checkVillageVisits(foundation, candidate);
  if (!checked.ok) return checked;
  return ok({ visits: checked.value, meeting });
}
