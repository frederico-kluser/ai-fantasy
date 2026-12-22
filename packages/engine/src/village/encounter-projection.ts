/**
 * Participant projection of a local meeting (village.md §3.4, ADR 0046,
 * LAR-03). Entry permission, presence and attention stay separate: the
 * projection exposes their visible groups and never turns an absent resident,
 * or one merely present, into a listener. The cast of the conversation scene is
 * cut at the legacy limit by an explicit policy; the residents left out stay
 * in the attention and in their agenda.
 */
import { compareIds, type CharacterId } from "../domain/ids.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { CAST_MAX } from "../generation/input.ts";
import { canEnterPlace } from "./foundation-query.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { MeetingEvent } from "./visits-types.ts";
import type { ResidentId, VillagePlaceId } from "./ids.ts";
import {
  ENCOUNTER_PROJECTION_POLICY_INPUT,
  ENCOUNTER_PROJECTION_VERSION,
  type EncounterError,
  type EncounterProjection,
  type EncounterProjectionPolicy,
  type EncounterProjectionRequest,
} from "./encounter-types.ts";
import { validInstant } from "./visits-common.ts";
import { checkVillageVisits } from "./visits-check.ts";
import { presentResidentsAtPlace } from "./visits-query.ts";
import type { VillageVisits } from "./visits-types.ts";

/** Cast limit of the conversation scene (presets §10: eight characters). */
export const ENCOUNTER_CAST_LIMIT = CAST_MAX;

const POLICY: EncounterProjectionPolicy = {
  castLimit: ENCOUNTER_CAST_LIMIT,
  ...ENCOUNTER_PROJECTION_POLICY_INPUT,
};

function allowedResidents(
  foundation: VillageFoundation,
  place: VillagePlaceId,
): readonly ResidentId[] {
  return foundation.identities.residents
    .map((identity) => identity.id)
    .filter((resident) => canEnterPlace(foundation, resident, place))
    .sort(compareIds);
}

interface CheckedMeeting {
  readonly meeting: MeetingEvent;
  readonly visits: VillageVisits;
}

function checkedMeeting(
  foundation: VillageFoundation,
  visits: VillageVisits,
  request: EncounterProjectionRequest,
): Result<CheckedMeeting, EncounterError> {
  const checked = checkVillageVisits(foundation, visits);
  if (!checked.ok) {
    return err({ code: "VISITS_ERROR", meetingId: request.meetingId, visits: checked.error });
  }
  if (!validInstant(request.at)) {
    return err({ code: "INVALID_PROJECTION", field: "at", meetingId: request.meetingId });
  }
  const meeting = checked.value.meetings.find((entry) => entry.eventId === request.meetingId);
  if (meeting === undefined) {
    return err({ code: "UNKNOWN_MEETING", meetingId: request.meetingId });
  }
  if (request.at < meeting.from || request.at >= meeting.until) {
    return err({
      code: "OUTSIDE_MEETING",
      meetingId: request.meetingId,
      instant: request.at,
    });
  }
  return ok({ meeting, visits: checked.value });
}

/**
 * Projects the participants of the meeting at `at`: the full attention, the
 * present residents, the cast cut by policy, the attention overflow, the
 * visible observers and the access group. A meeting outside its interval, an
 * unknown meeting or an invalid visits state is refused without changes.
 */
export function projectEncounterParticipants(
  foundation: VillageFoundation,
  visits: VillageVisits,
  request: EncounterProjectionRequest,
): Result<EncounterProjection, EncounterError> {
  const checked = checkedMeeting(foundation, visits, request);
  if (!checked.ok) return checked;
  const { meeting, visits: valid } = checked.value;
  const attention = meeting.attention;
  const present = presentResidentsAtPlace(foundation, valid, meeting.place, request.at);
  const attentive = new Set<number>(attention);
  return ok({
    formatVersion: ENCOUNTER_PROJECTION_VERSION,
    meetingId: request.meetingId,
    place: meeting.place,
    at: request.at,
    groups: {
      attention,
      present,
      cast: attention.slice(0, ENCOUNTER_CAST_LIMIT),
      castOverflow: attention.slice(ENCOUNTER_CAST_LIMIT),
      observers: present.filter((resident) => !attentive.has(resident)),
      allowed: allowedResidents(foundation, meeting.place),
    },
    policy: POLICY,
  });
}

/**
 * The resident bound to a character of the scene: the cast is sorted by
 * resident id, so the character id is the position in the cast.
 */
export function encounterResidentOf(
  projection: EncounterProjection,
  character: CharacterId,
): ResidentId | null {
  const resident = projection.groups.cast[character];
  return resident ?? null;
}

/** The character bound to a resident of the cast, or `null` when it is outside it. */
export function encounterCharacterOf(
  projection: EncounterProjection,
  resident: ResidentId,
): CharacterId | null {
  const index = projection.groups.cast.indexOf(resident);
  // The position in a validated cast is a small safe integer; it earns the brand.
  return index < 0 ? null : (index as CharacterId);
}
