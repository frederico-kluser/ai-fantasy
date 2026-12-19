/**
 * Synthetic visits, moves and meetings for LAR-02 tests. Every instant, id and
 * capacity is synthetic; the helpers build valid states through the public
 * operations and unwrap a refusal as a broken fixture.
 */
import type {
  ArchiveNews,
  ArchiveProjection,
  VillageArchive,
} from "../../src/village/archive-types.ts";
import { emptyVillageArchive, projectVillageArchive } from "../../src/village/archive.ts";
import type { VillageFoundation } from "../../src/village/foundation-types.ts";
import type { VillageFactId } from "../../src/village/ids.ts";
import {
  emptyVillageVisits,
  planMeeting,
  planMove,
  planStay,
  recordMeetingMemories,
  type AgendaStayRequest,
  type MeetingRequest,
  type MoveRequest,
  type VisitsError,
  type VillageVisits,
} from "../../src/village/visits.ts";
import { instant, value } from "./village.ts";
import {
  baseFoundation,
  factId,
  foundationWithPlace,
  placeId,
  residentId,
} from "./village-foundation.ts";

/** Request for one planned stay of a resident at a place. */
export function stayRequest(
  event: number,
  resident: number,
  place: number,
  activity: AgendaStayRequest["activity"],
  span: readonly [number, number],
): AgendaStayRequest {
  return {
    eventId: factId(event),
    resident: residentId(resident),
    place: placeId(place),
    activity,
    from: instant(span[0]),
    until: instant(span[1]),
  };
}

/** Request for one logical move with its unavailability time. */
export function moveRequest(
  event: number,
  resident: number,
  places: readonly [number, number],
  departAt: number,
  unavailableSeconds: number,
): MoveRequest {
  return {
    eventId: factId(event),
    resident: residentId(resident),
    fromPlace: placeId(places[0]),
    toPlace: placeId(places[1]),
    departAt: instant(departAt),
    unavailableSeconds,
  };
}

/** Request for one meeting with its attention set. */
export function meetingRequest(
  event: number,
  place: number,
  from: number,
  until: number,
  attention: readonly number[],
): MeetingRequest {
  return {
    eventId: factId(event),
    place: placeId(place),
    from: instant(from),
    until: instant(until),
    attention: attention.map(residentId),
  };
}

/** Plans one stay and unwraps the new state. */
export function planStayOk(
  foundation: VillageFoundation,
  visits: VillageVisits,
  request: AgendaStayRequest,
): VillageVisits {
  return value(planStay(foundation, visits, request)).visits;
}

/** Plans one stay and returns its typed failure. */
export function stayError(
  foundation: VillageFoundation,
  visits: VillageVisits,
  request: AgendaStayRequest,
): VisitsError {
  const planned = planStay(foundation, visits, request);
  if (planned.ok) throw new Error("expected a stay failure");
  return planned.error;
}

/** Plans several stays in the given order and returns the final state. */
export function planStays(
  foundation: VillageFoundation,
  requests: readonly AgendaStayRequest[],
): VillageVisits {
  let visits = emptyVillageVisits();
  for (const request of requests) visits = planStayOk(foundation, visits, request);
  return visits;
}

/** Plans one meeting and unwraps the new state. */
export function planMeetingOk(
  foundation: VillageFoundation,
  visits: VillageVisits,
  request: MeetingRequest,
): VillageVisits {
  return value(planMeeting(foundation, visits, request)).visits;
}

/** Plans one meeting and returns its typed failure. */
export function meetingError(
  foundation: VillageFoundation,
  visits: VillageVisits,
  request: MeetingRequest,
): VisitsError {
  const planned = planMeeting(foundation, visits, request);
  if (planned.ok) throw new Error("expected a meeting failure");
  return planned.error;
}

/** Plans one move and unwraps the new state. */
export function planMoveOk(
  foundation: VillageFoundation,
  visits: VillageVisits,
  request: MoveRequest,
): VillageVisits {
  return value(planMove(foundation, visits, request)).visits;
}

/** Plans one move and returns its typed failure. */
export function moveError(
  foundation: VillageFoundation,
  visits: VillageVisits,
  request: MoveRequest,
): VisitsError {
  const planned = planMove(foundation, visits, request);
  if (planned.ok) throw new Error("expected a move failure");
  return planned.error;
}

/** Foundation whose workshop admits residents 0, 4 and 5 (capacity 3). */
export function workshopFoundation(): VillageFoundation {
  return foundationWithPlace(baseFoundation(), 3, {
    capacity: 3,
    allowed: [0, 4, 5].map(residentId),
  });
}

/**
 * Foundation where the allowed places form a cycle: 0 and 2 share home 0,
 * 1 and 2 share the workshop, 0 and 1 share the square, and the trio shares
 * no place.
 */
export function cyclicFoundation(): VillageFoundation {
  const home = foundationWithPlace(baseFoundation(), 0, {
    allowed: [0, 2].map(residentId),
  });
  const workshop = foundationWithPlace(home, 3, {
    allowed: [1, 2].map(residentId),
  });
  return foundationWithPlace(workshop, 4, {
    allowed: [0, 1].map(residentId),
  });
}

export interface WorkshopPlan {
  readonly foundation: VillageFoundation;
  readonly visits: VillageVisits;
  readonly moveId: VillageFactId;
  readonly earlierMeetingId: VillageFactId;
  readonly secretMeetingId: VillageFactId;
}

/**
 * Residents 0, 4 and 5 work at the workshop. Resident 0 meets 4 and 5 at
 * 22,000, then leaves the workshop at 30,000 with 600 seconds of
 * unavailability and arrives home at 30,600. The secret between 4 and 5
 * happens at 31,000, after 0 has left.
 */
export function workshopPlan(): WorkshopPlan {
  const foundation = workshopFoundation();
  const stays = planStays(foundation, [
    stayRequest(1, 0, 3, "WORK", [21_600, 30_000]),
    stayRequest(2, 0, 0, "REST", [30_600, 40_000]),
    stayRequest(3, 4, 3, "WORK", [21_600, 36_000]),
    stayRequest(4, 5, 3, "WORK", [21_600, 36_000]),
  ]);
  const moved = planMoveOk(foundation, stays, moveRequest(5, 0, [3, 0], 30_000, 600));
  const earlier = planMeetingOk(foundation, moved, meetingRequest(6, 3, 22_000, 23_000, [0, 4, 5]));
  const secret = planMeetingOk(foundation, earlier, meetingRequest(7, 3, 31_000, 32_000, [4, 5]));
  return {
    foundation,
    visits: secret,
    moveId: factId(5),
    earlierMeetingId: factId(6),
    secretMeetingId: factId(7),
  };
}

export interface WorkshopMemories {
  readonly plan: WorkshopPlan;
  readonly firstArchive: VillageArchive;
  readonly secondArchive: VillageArchive;
  readonly earlierNews: readonly ArchiveNews[];
  readonly secretNews: readonly ArchiveNews[];
  readonly projection0: ArchiveProjection;
  readonly projection4: ArchiveProjection;
  readonly projection5: ArchiveProjection;
}

/** Records the two workshop meetings and projects the archive for attendees. */
export function recordWorkshopMemories(): WorkshopMemories {
  const plan = workshopPlan();
  const first = value(
    recordMeetingMemories(
      emptyVillageArchive(),
      plan.foundation,
      plan.visits,
      plan.earlierMeetingId,
    ),
  );
  const second = value(
    recordMeetingMemories(first.archive, plan.foundation, plan.visits, plan.secretMeetingId),
  );
  const observer = (resident: number) =>
    ({ kind: "RESIDENT", resident: residentId(resident) }) as const;
  return {
    plan,
    firstArchive: first.archive,
    secondArchive: second.archive,
    earlierNews: first.news,
    secretNews: second.news,
    projection0: value(
      projectVillageArchive(second.archive, { observer: observer(0), at: instant(50_000) }),
    ),
    projection4: value(
      projectVillageArchive(second.archive, { observer: observer(4), at: instant(50_000) }),
    ),
    projection5: value(
      projectVillageArchive(second.archive, { observer: observer(5), at: instant(50_000) }),
    ),
  };
}

export interface AttentionScenario {
  readonly foundation: VillageFoundation;
  readonly visits: VillageVisits;
  readonly memories: { readonly archive: VillageArchive; readonly news: readonly ArchiveNews[] };
  readonly projection1: ArchiveProjection;
  readonly projection2: ArchiveProjection;
}

/**
 * Residents 0, 1 and 2 are present at the square; only 0 and 1 attend the
 * meeting. The private news reaches the attention set, never the third
 * resident who is merely present.
 */
export function presenceWithoutAttentionScenario(): AttentionScenario {
  const foundation = baseFoundation();
  const stays = planStays(foundation, [
    stayRequest(11, 0, 4, "LEISURE", [30_000, 31_000]),
    stayRequest(12, 1, 4, "LEISURE", [30_000, 31_000]),
    stayRequest(13, 2, 4, "LEISURE", [30_000, 31_000]),
  ]);
  const withMeeting = planMeetingOk(
    foundation,
    stays,
    meetingRequest(14, 4, 30_000, 31_000, [0, 1]),
  );
  const recorded = value(
    recordMeetingMemories(emptyVillageArchive(), foundation, withMeeting, factId(14)),
  );
  const observer = (resident: number) =>
    ({ kind: "RESIDENT", resident: residentId(resident) }) as const;
  return {
    foundation,
    visits: withMeeting,
    memories: { archive: recorded.archive, news: recorded.news },
    projection1: value(
      projectVillageArchive(recorded.archive, { observer: observer(1), at: instant(40_000) }),
    ),
    projection2: value(
      projectVillageArchive(recorded.archive, { observer: observer(2), at: instant(40_000) }),
    ),
  };
}

export interface CyclicPlan {
  readonly foundation: VillageFoundation;
  readonly visits: VillageVisits;
  readonly trioError: VisitsError;
}

/**
 * Each pair meets at its own shared place, at different times: 0 and 2 at
 * home 0, 1 and 2 at the workshop, 0 and 1 at the square. The trio request asks
 * for the square and is refused for lack of a common place.
 */
export function cyclicPlan(): CyclicPlan {
  const foundation = cyclicFoundation();
  const stays = planStays(foundation, [
    stayRequest(21, 0, 0, "LEISURE", [30_000, 31_000]),
    stayRequest(22, 2, 0, "LEISURE", [30_000, 31_000]),
    stayRequest(23, 1, 3, "LEISURE", [32_000, 33_000]),
    stayRequest(24, 2, 3, "LEISURE", [32_000, 33_000]),
    stayRequest(25, 0, 4, "LEISURE", [34_000, 35_000]),
    stayRequest(26, 1, 4, "LEISURE", [34_000, 35_000]),
  ]);
  const firstPair = planMeetingOk(foundation, stays, meetingRequest(31, 0, 30_000, 31_000, [0, 2]));
  const secondPair = planMeetingOk(
    foundation,
    firstPair,
    meetingRequest(32, 3, 32_000, 33_000, [1, 2]),
  );
  const thirdPair = planMeetingOk(
    foundation,
    secondPair,
    meetingRequest(33, 4, 34_000, 35_000, [0, 1]),
  );
  return {
    foundation,
    visits: thirdPair,
    trioError: meetingError(
      foundation,
      thirdPair,
      meetingRequest(34, 4, 34_000, 35_000, [0, 1, 2]),
    ),
  };
}

export interface StaggeredScenario {
  readonly foundation: VillageFoundation;
  readonly visits: VillageVisits;
  readonly pairMeeting: VillageVisits;
  readonly trioError: VisitsError;
}

/**
 * Three stays at the square overlap pairwise but never all together: resident
 * 0 leaves before 2 arrives. A pair meeting succeeds; the trio has no common
 * time.
 */
export function staggeredSquareScenario(): StaggeredScenario {
  const foundation = baseFoundation();
  const visits = planStays(foundation, [
    stayRequest(41, 0, 4, "LEISURE", [30_000, 31_000]),
    stayRequest(42, 1, 4, "LEISURE", [30_500, 31_500]),
    stayRequest(43, 2, 4, "LEISURE", [31_100, 32_000]),
  ]);
  return {
    foundation,
    visits,
    pairMeeting: planMeetingOk(foundation, visits, meetingRequest(44, 4, 30_500, 31_000, [0, 1])),
    trioError: meetingError(foundation, visits, meetingRequest(45, 4, 30_500, 31_000, [0, 1, 2])),
  };
}

/**
 * A square day with three leisure stays and one meeting, planned in the
 * given resident order to compare canonical results.
 */
export function squareDay(foundation: VillageFoundation, order: readonly number[]): VillageVisits {
  let visits = emptyVillageVisits();
  for (const resident of order) {
    visits = planStayOk(
      foundation,
      visits,
      stayRequest(400 + resident, resident, 4, "LEISURE", [30_000, 31_000]),
    );
  }
  return planMeetingOk(foundation, visits, meetingRequest(500, 4, 30_000, 31_000, [0, 1]));
}
