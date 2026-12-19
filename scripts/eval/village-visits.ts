/**
 * Reproducible visits, presence and local encounters case for LAR-02. It reads
 * the checked-in two-family foundation, plans stays, a move with unavailability
 * and meetings, records meeting memories and observes the three prompt cases
 * plus the place and time intersections. No clock, randomness, network or
 * model is used.
 */
import { readFileSync } from "node:fs";

import {
  emptyVillageArchive,
  emptyVillageVisits,
  parseVillageFoundation,
  parseVillageVisits,
  planMeeting,
  planMove,
  planStay,
  presenceIndex,
  presenceOfResidentAt,
  presentResidentsAtPlace,
  projectVillageArchive,
  recordMeetingMemories,
  commonMeetingOptions,
  type AgendaStayRequest,
  type Instant,
  type MeetingRequest,
  type MoveRequest,
  type ResidentId,
  type VillageFactId,
  type VillageFoundation,
  type VillageArchive,
  type VillagePlaceId,
  type VillagePlaceRecord,
  type VillageVisits,
  type VisitsError,
  type VisitActivity,
} from "@ai-fantasy/engine";

const FIXTURE_URL = new URL("../../eval/village/foundation/two-families.json", import.meta.url);

function resident(value: number): ResidentId {
  // Fixture ids are integers already validated by the foundation schema.
  return value as ResidentId;
}

function place(value: number): VillagePlaceId {
  // Fixture ids are integers already validated by the foundation schema.
  return value as VillagePlaceId;
}

function fact(value: number): VillageFactId {
  // Fixture ids are integers checked by the stable event id rule.
  return value as VillageFactId;
}

function instant(value: number): Instant {
  // Fixture instants are non-negative safe integers.
  return value as Instant;
}

function unwrap<T>(
  outcome:
    | { readonly ok: true; readonly value: T }
    | { readonly ok: false; readonly error: { readonly code: string } },
): T {
  if (!outcome.ok) throw new Error(`unexpected failure: ${outcome.error.code}`);
  return outcome.value;
}

function refusal(
  outcome:
    | { readonly ok: true; readonly value: unknown }
    | { readonly ok: false; readonly error: VisitsError },
): VisitsError {
  if (outcome.ok) throw new Error("expected a visits refusal");
  return outcome.error;
}

function stayRequest(
  event: number,
  who: number,
  where: number,
  activity: VisitActivity,
  span: readonly [number, number],
): AgendaStayRequest {
  return {
    eventId: fact(event),
    resident: resident(who),
    place: place(where),
    activity,
    from: instant(span[0]),
    until: instant(span[1]),
  };
}

function moveRequest(
  event: number,
  who: number,
  places: readonly [number, number],
  departAt: number,
  unavailableSeconds: number,
): MoveRequest {
  return {
    eventId: fact(event),
    resident: resident(who),
    fromPlace: place(places[0]),
    toPlace: place(places[1]),
    departAt: instant(departAt),
    unavailableSeconds,
  };
}

function meetingRequest(
  event: number,
  where: number,
  from: number,
  until: number,
  attention: readonly number[],
): MeetingRequest {
  return {
    eventId: fact(event),
    place: place(where),
    from: instant(from),
    until: instant(until),
    attention: attention.map(resident),
  };
}

function replacePlace(
  foundation: VillageFoundation,
  target: number,
  change: Partial<Pick<VillagePlaceRecord, "capacity" | "allowed">>,
): VillageFoundation {
  return {
    ...foundation,
    places: foundation.places.map((record) =>
      record.id === place(target) ? { ...record, ...change } : record,
    ),
  };
}

function workshopFoundation(base: VillageFoundation): VillageFoundation {
  return replacePlace(base, 3, { capacity: 3, allowed: [0, 4, 5].map(resident) });
}

function cyclicFoundation(base: VillageFoundation): VillageFoundation {
  const home = replacePlace(base, 0, { allowed: [0, 2].map(resident) });
  const workshop = replacePlace(home, 3, { allowed: [1, 2].map(resident) });
  return replacePlace(workshop, 4, { allowed: [0, 1].map(resident) });
}

/** Raw checked-in foundation fixture. */
export function loadFixtureRaw(): unknown {
  return JSON.parse(readFileSync(FIXTURE_URL, "utf8"));
}

/** Parsed checked-in foundation; a broken fixture throws. */
export function loadFoundation(): VillageFoundation {
  return unwrap(parseVillageFoundation(loadFixtureRaw()));
}

function closedDoor(base: VillageFoundation): {
  readonly code: string;
  readonly resident: number | undefined;
  readonly place: number | undefined;
  readonly stays: number;
} {
  const visits = emptyVillageVisits();
  const failed = refusal(planStay(base, visits, stayRequest(100, 5, 3, "VISIT", [21_600, 22_200])));
  return {
    code: failed.code,
    resident: failed.resident,
    place: failed.place,
    stays: visits.stays.length,
  };
}

function coincident(base: VillageFoundation): {
  readonly code: string;
  readonly resident: number | undefined;
  readonly stays: number;
} {
  const first = unwrap(
    planStay(base, emptyVillageVisits(), stayRequest(101, 0, 3, "WORK", [21_600, 30_000])),
  );
  const failed = refusal(
    planStay(base, first.visits, stayRequest(102, 0, 4, "LEISURE", [29_000, 32_000])),
  );
  return { code: failed.code, resident: failed.resident, stays: first.visits.stays.length };
}

interface WorkshopPlan {
  readonly foundation: VillageFoundation;
  readonly visits: VillageVisits;
  readonly moveId: VillageFactId;
  readonly earlierMeetingId: VillageFactId;
  readonly secretMeetingId: VillageFactId;
}

function workshopPlan(base: VillageFoundation): WorkshopPlan {
  const foundation = workshopFoundation(base);
  let visits = emptyVillageVisits();
  visits = unwrap(
    planStay(foundation, visits, stayRequest(1, 0, 3, "WORK", [21_600, 30_000])),
  ).visits;
  visits = unwrap(
    planStay(foundation, visits, stayRequest(2, 0, 0, "REST", [30_600, 40_000])),
  ).visits;
  visits = unwrap(
    planStay(foundation, visits, stayRequest(3, 4, 3, "WORK", [21_600, 36_000])),
  ).visits;
  visits = unwrap(
    planStay(foundation, visits, stayRequest(4, 5, 3, "WORK", [21_600, 36_000])),
  ).visits;
  visits = unwrap(planMove(foundation, visits, moveRequest(5, 0, [3, 0], 30_000, 600))).visits;
  visits = unwrap(
    planMeeting(foundation, visits, meetingRequest(6, 3, 22_000, 23_000, [0, 4, 5])),
  ).visits;
  visits = unwrap(
    planMeeting(foundation, visits, meetingRequest(7, 3, 31_000, 32_000, [4, 5])),
  ).visits;
  return {
    foundation,
    visits,
    moveId: fact(5),
    earlierMeetingId: fact(6),
    secretMeetingId: fact(7),
  };
}

function workshopMemories(base: VillageFoundation) {
  const plan = workshopPlan(base);
  const first = unwrap(
    recordMeetingMemories(
      emptyVillageArchive(),
      plan.foundation,
      plan.visits,
      plan.earlierMeetingId,
    ),
  );
  const second = unwrap(
    recordMeetingMemories(first.archive, plan.foundation, plan.visits, plan.secretMeetingId),
  );
  return { plan, first, second };
}

function projectionFacts(archive: VillageArchive, who: number): readonly number[] {
  const projection = unwrap(
    projectVillageArchive(archive, {
      observer: { kind: "RESIDENT", resident: resident(who) },
      at: instant(50_000),
    }),
  );
  return projection.facts.map((entry) => entry.occurredAt);
}

function secret(base: VillageFoundation): {
  readonly move: number;
  readonly arriveAt: number;
  readonly absentAtDeparture: boolean;
  readonly absentBeforeArrival: boolean;
  readonly presenceAtArrival: number | null;
  readonly workshopAtSecret: readonly number[];
  readonly earlierRecipients: readonly number[];
  readonly secretRecipients: readonly number[];
  readonly departedFacts: readonly number[];
  readonly attendeeFacts: readonly number[];
  readonly archiveFacts: number;
} {
  const { plan, first, second } = workshopMemories(base);
  const move = plan.visits.moves.find((candidate) => candidate.eventId === plan.moveId);
  if (move === undefined) throw new Error("workshop move is missing");
  const arrival = presenceOfResidentAt(plan.foundation, plan.visits, resident(0), instant(30_600));
  return {
    move: move.unavailableSeconds,
    arriveAt: move.arriveAt,
    absentAtDeparture:
      presenceOfResidentAt(plan.foundation, plan.visits, resident(0), instant(30_000)) === null,
    absentBeforeArrival:
      presenceOfResidentAt(plan.foundation, plan.visits, resident(0), instant(30_599)) === null,
    presenceAtArrival: arrival?.place ?? null,
    workshopAtSecret: [
      ...presentResidentsAtPlace(plan.foundation, plan.visits, place(3), instant(31_000)),
    ],
    earlierRecipients: first.news.map((copy) => copy.receipt.resident),
    secretRecipients: second.news.map((copy) => copy.receipt.resident),
    departedFacts: projectionFacts(second.archive, 0),
    attendeeFacts: projectionFacts(second.archive, 4),
    archiveFacts: second.archive.facts.length,
  };
}

function cyclicMeetings(base: VillageFoundation): {
  readonly foundation: VillageFoundation;
  readonly visits: VillageVisits;
  readonly trio: VisitsError;
} {
  const foundation = cyclicFoundation(base);
  let visits = emptyVillageVisits();
  const stays = [
    stayRequest(21, 0, 0, "LEISURE", [30_000, 31_000]),
    stayRequest(22, 2, 0, "LEISURE", [30_000, 31_000]),
    stayRequest(23, 1, 3, "LEISURE", [32_000, 33_000]),
    stayRequest(24, 2, 3, "LEISURE", [32_000, 33_000]),
    stayRequest(25, 0, 4, "LEISURE", [34_000, 35_000]),
    stayRequest(26, 1, 4, "LEISURE", [34_000, 35_000]),
  ];
  for (const request of stays) visits = unwrap(planStay(foundation, visits, request)).visits;
  visits = unwrap(
    planMeeting(foundation, visits, meetingRequest(31, 0, 30_000, 31_000, [0, 2])),
  ).visits;
  visits = unwrap(
    planMeeting(foundation, visits, meetingRequest(32, 3, 32_000, 33_000, [1, 2])),
  ).visits;
  visits = unwrap(
    planMeeting(foundation, visits, meetingRequest(33, 4, 34_000, 35_000, [0, 1])),
  ).visits;
  const trio = refusal(
    planMeeting(foundation, visits, meetingRequest(34, 4, 34_000, 35_000, [0, 1, 2])),
  );
  return { foundation, visits, trio };
}

function cyclic(base: VillageFoundation): {
  readonly pairs: readonly (readonly {
    readonly place: number;
    readonly from: number;
    readonly until: number;
  }[])[];
  readonly trio: readonly {
    readonly place: number;
    readonly from: number;
    readonly until: number;
  }[];
  readonly trioCode: string;
  readonly attention: readonly (readonly number[])[];
} {
  const built = cyclicMeetings(base);
  const window = { from: instant(30_000), until: instant(36_000) };
  const pair = (first: number, second: number) =>
    commonMeetingOptions(
      built.foundation,
      built.visits,
      [resident(first), resident(second)],
      window,
    ).map((option) => ({ place: option.place, from: option.from, until: option.until }));
  return {
    pairs: [pair(0, 2), pair(1, 2), pair(0, 1)],
    trio: commonMeetingOptions(
      built.foundation,
      built.visits,
      [resident(0), resident(1), resident(2)],
      window,
    ).map((option) => ({ place: option.place, from: option.from, until: option.until })),
    trioCode: built.trio.code,
    attention: built.visits.meetings.map((meeting) => [...meeting.attention]),
  };
}

function staggered(base: VillageFoundation): {
  readonly trioOptions: number;
  readonly pairMeetings: number;
  readonly trioCode: string;
  readonly trioResident: number | undefined;
} {
  let visits = emptyVillageVisits();
  const stays = [
    stayRequest(41, 0, 4, "LEISURE", [30_000, 31_000]),
    stayRequest(42, 1, 4, "LEISURE", [30_500, 31_500]),
    stayRequest(43, 2, 4, "LEISURE", [31_100, 32_000]),
  ];
  for (const request of stays) visits = unwrap(planStay(base, visits, request)).visits;
  const withPair = unwrap(
    planMeeting(base, visits, meetingRequest(44, 4, 30_500, 31_000, [0, 1])),
  ).visits;
  const trio = refusal(planMeeting(base, visits, meetingRequest(45, 4, 30_500, 31_000, [0, 1, 2])));
  return {
    trioOptions: commonMeetingOptions(base, visits, [resident(0), resident(1), resident(2)], {
      from: instant(30_000),
      until: instant(32_000),
    }).length,
    pairMeetings: withPair.meetings.length,
    trioCode: trio.code,
    trioResident: trio.resident,
  };
}

function squareDay(base: VillageFoundation, order: readonly number[]): VillageVisits {
  let visits = emptyVillageVisits();
  for (const who of order) {
    visits = unwrap(
      planStay(base, visits, stayRequest(400 + who, who, 4, "LEISURE", [30_000, 31_000])),
    ).visits;
  }
  return unwrap(planMeeting(base, visits, meetingRequest(500, 4, 30_000, 31_000, [0, 1]))).visits;
}

function deterministic(base: VillageFoundation): {
  readonly sameState: boolean;
  readonly samePresence: boolean;
  readonly sameJson: boolean;
  readonly roundTrip: boolean;
} {
  const forward = squareDay(base, [0, 1, 2]);
  const reverse = squareDay(base, [2, 1, 0]);
  const parsed = parseVillageVisits(JSON.parse(JSON.stringify(forward)) as unknown, base);
  return {
    sameState: JSON.stringify(forward) === JSON.stringify(reverse),
    samePresence:
      JSON.stringify(presenceIndex(base, forward)) === JSON.stringify(presenceIndex(base, reverse)),
    sameJson: JSON.stringify(forward) === JSON.stringify(reverse),
    roundTrip: parsed.ok,
  };
}

/** Observed evidence of the LAR-02 visits case. */
export interface VisitsObservation {
  readonly closedDoor: ReturnType<typeof closedDoor>;
  readonly coincident: ReturnType<typeof coincident>;
  readonly secret: ReturnType<typeof secret>;
  readonly cyclic: ReturnType<typeof cyclic>;
  readonly staggered: ReturnType<typeof staggered>;
  readonly deterministic: ReturnType<typeof deterministic>;
}

/** Builds the reproducible observation of the visits case. */
export function observeVisits(base: VillageFoundation): VisitsObservation {
  return {
    closedDoor: closedDoor(base),
    coincident: coincident(base),
    secret: secret(base),
    cyclic: cyclic(base),
    staggered: staggered(base),
    deterministic: deterministic(base),
  };
}

/* v8 ignore start -- @preserve: command entry point, run by node scripts/eval/village-visits.ts */
if (import.meta.main) {
  console.log(JSON.stringify(observeVisits(loadFoundation()), null, 2));
}
/* v8 ignore stop -- @preserve */
