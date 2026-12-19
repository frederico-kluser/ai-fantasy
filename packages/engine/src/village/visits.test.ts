import { describe, expect, it } from "vitest";

import { canEnterPlace, knowsPlaceOffer } from "./foundation.ts";
import { parseVillageVisits } from "./visits-schema.ts";
import {
  agendaOfResident,
  commonMeetingOptions,
  emptyVillageVisits,
  planStay,
  presenceIndex,
  presenceOfResidentAt,
  presentResidentsAtPlace,
} from "./visits.ts";
import { instant } from "../../test/support/village.ts";
import {
  baseFoundation,
  factId,
  foundationWithPlace,
  placeId,
  residentId,
} from "../../test/support/village-foundation.ts";
import {
  cyclicPlan,
  meetingError,
  meetingRequest,
  planStayOk,
  planStays,
  planMeetingOk,
  presenceWithoutAttentionScenario,
  recordWorkshopMemories,
  squareDay,
  staggeredSquareScenario,
  stayError,
  stayRequest,
  workshopPlan,
} from "../../test/support/village-visits.ts";

describe("village visits (LAR-02)", () => {
  it("given a visitor at a closed door when planning the visit then ENTRY_DENIED names the place and the state stays empty", () => {
    const foundation = baseFoundation();
    const visits = emptyVillageVisits();
    const request = stayRequest(100, 5, 3, "VISIT", [21_600, 22_200]);

    expect(knowsPlaceOffer(foundation, residentId(5), placeId(3), "WORK")).toBe(true);
    expect(canEnterPlace(foundation, residentId(5), placeId(3))).toBe(false);
    expect(planStay(foundation, visits, request)).toMatchObject({
      ok: false,
      error: { code: "ENTRY_DENIED", resident: residentId(5), place: placeId(3) },
    });
    expect(visits).toEqual(emptyVillageVisits());
  });

  it("given an authorized visit when planning the stay then the visitor enters the host place agenda", () => {
    const foundation = baseFoundation();
    const visits = planStayOk(
      foundation,
      emptyVillageVisits(),
      stayRequest(101, 3, 0, "VISIT", [21_600, 23_000]),
    );

    expect(agendaOfResident(visits, residentId(3))).toEqual([
      {
        eventId: factId(101),
        resident: residentId(3),
        place: placeId(0),
        activity: "VISIT",
        from: instant(21_600),
        until: instant(23_000),
      },
    ]);
    expect(presenceOfResidentAt(foundation, visits, residentId(3), instant(22_000))).toMatchObject({
      place: placeId(0),
      from: instant(21_600),
      until: instant(23_000),
    });
  });

  it("given two stays that overlap for one resident when planning the second then AGENDA_CONFLICT keeps only the first", () => {
    const foundation = baseFoundation();
    const visits = planStayOk(
      foundation,
      emptyVillageVisits(),
      stayRequest(102, 0, 3, "WORK", [21_600, 30_000]),
    );

    expect(
      stayError(foundation, visits, stayRequest(103, 0, 4, "LEISURE", [29_000, 32_000])),
    ).toMatchObject({ code: "AGENDA_CONFLICT", resident: residentId(0) });
    expect(visits.stays).toHaveLength(1);
  });

  it("given a workshop departure before a secret when recording the meetings then the departed resident gets no memory of it", () => {
    const memories = recordWorkshopMemories();

    expect(memories.earlierNews.map((copy) => copy.receipt.resident)).toEqual([
      residentId(0),
      residentId(4),
      residentId(5),
    ]);
    expect(memories.secretNews.map((copy) => copy.receipt.resident)).toEqual([
      residentId(4),
      residentId(5),
    ]);
    expect(memories.projection0.facts.map((fact) => fact.occurredAt)).toEqual([instant(22_000)]);
    expect(memories.projection0.news).toHaveLength(1);
    expect(memories.projection4.facts.map((fact) => fact.occurredAt)).toEqual([
      instant(22_000),
      instant(31_000),
    ]);
    expect(memories.projection4.news).toHaveLength(2);
    expect(memories.secondArchive.facts).toHaveLength(2);
  });

  it("given a move with unavailability when querying presence then the resident is absent in transit and arrives at the destination", () => {
    const plan = workshopPlan();
    const foundation = plan.foundation;

    expect(plan.visits.moves).toEqual([
      {
        eventId: factId(5),
        resident: residentId(0),
        fromPlace: placeId(3),
        toPlace: placeId(0),
        departAt: instant(30_000),
        unavailableSeconds: 600,
        arriveAt: instant(30_600),
      },
    ]);
    expect(
      presenceOfResidentAt(foundation, plan.visits, residentId(0), instant(29_999)),
    ).toMatchObject({ place: placeId(3), until: instant(30_000) });
    expect(
      presenceOfResidentAt(foundation, plan.visits, residentId(0), instant(30_000)),
    ).toBeNull();
    expect(
      presenceOfResidentAt(foundation, plan.visits, residentId(0), instant(30_599)),
    ).toBeNull();
    expect(
      presenceOfResidentAt(foundation, plan.visits, residentId(0), instant(30_600)),
    ).toMatchObject({ place: placeId(0), from: instant(30_600), until: instant(40_000) });
    expect(presentResidentsAtPlace(foundation, plan.visits, placeId(3), instant(31_000))).toEqual([
      residentId(4),
      residentId(5),
    ]);
  });

  it("given a resident present at the meeting place but outside its attention when recording then only the attention set receives memories", () => {
    const scenario = presenceWithoutAttentionScenario();

    expect(scenario.memories.news.map((copy) => copy.receipt.resident)).toEqual([
      residentId(0),
      residentId(1),
    ]);
    expect(scenario.projection1.facts).toHaveLength(1);
    expect(scenario.projection1.news).toHaveLength(1);
    expect(scenario.projection2.facts).toEqual([]);
    expect(scenario.projection2.news).toEqual([]);
  });

  it("given overlapping meetings for one resident when planning the second then MEETING_CONFLICT refuses it", () => {
    const foundation = baseFoundation();
    const visits = planStays(foundation, [
      stayRequest(201, 0, 4, "LEISURE", [30_000, 32_000]),
      stayRequest(202, 1, 4, "LEISURE", [30_000, 32_000]),
      stayRequest(203, 2, 4, "LEISURE", [30_500, 31_500]),
    ]);
    const withFirst = planMeetingOk(
      foundation,
      visits,
      meetingRequest(301, 4, 30_000, 31_000, [0, 1]),
    );

    expect(
      meetingError(foundation, withFirst, meetingRequest(302, 4, 30_500, 31_500, [0, 2])),
    ).toMatchObject({ code: "MEETING_CONFLICT", resident: residentId(0) });
    expect(withFirst.meetings).toHaveLength(1);
  });

  it("given a cycle of allowed places when planning meetings then each pair finds its common place and the trio has none", () => {
    const plan = cyclicPlan();
    const window = { from: instant(30_000), until: instant(36_000) };

    expect(
      commonMeetingOptions(plan.foundation, plan.visits, [residentId(0), residentId(2)], window),
    ).toEqual([{ place: placeId(0), from: instant(30_000), until: instant(31_000) }]);
    expect(
      commonMeetingOptions(plan.foundation, plan.visits, [residentId(1), residentId(2)], window),
    ).toEqual([{ place: placeId(3), from: instant(32_000), until: instant(33_000) }]);
    expect(
      commonMeetingOptions(plan.foundation, plan.visits, [residentId(0), residentId(1)], window),
    ).toEqual([{ place: placeId(4), from: instant(34_000), until: instant(35_000) }]);
    expect(
      commonMeetingOptions(
        plan.foundation,
        plan.visits,
        [residentId(0), residentId(1), residentId(2)],
        window,
      ),
    ).toEqual([]);
    expect(plan.visits.meetings.map((meeting) => meeting.attention)).toEqual([
      [residentId(0), residentId(2)],
      [residentId(1), residentId(2)],
      [residentId(0), residentId(1)],
    ]);
    expect(plan.trioError).toMatchObject({ code: "NO_COMMON_PLACE", place: placeId(4) });
  });

  it("given staggered stays at one place when planning the trio then NOT_PRESENT refuses the missing common time", () => {
    const scenario = staggeredSquareScenario();
    const window = { from: instant(30_000), until: instant(32_000) };

    expect(
      commonMeetingOptions(
        scenario.foundation,
        scenario.visits,
        [residentId(0), residentId(1), residentId(2)],
        window,
      ),
    ).toEqual([]);
    expect(scenario.pairMeeting.meetings).toHaveLength(1);
    expect(scenario.trioError).toMatchObject({
      code: "NOT_PRESENT",
      resident: residentId(2),
      place: placeId(4),
    });
  });

  it("given a place at capacity when planning another stay then CAPACITY_EXCEEDED keeps the previous stays", () => {
    const foundation = foundationWithPlace(baseFoundation(), 4, { capacity: 1 });
    const visits = planStayOk(
      foundation,
      emptyVillageVisits(),
      stayRequest(601, 0, 4, "LEISURE", [30_000, 31_000]),
    );

    expect(
      stayError(foundation, visits, stayRequest(602, 1, 4, "LEISURE", [30_000, 31_000])),
    ).toMatchObject({ code: "CAPACITY_EXCEEDED", place: placeId(4), capacity: 1, count: 2 });
    expect(visits.stays).toHaveLength(1);
  });

  it("given the same day planned in opposite orders when comparing then the visits state and presence index are identical", () => {
    const foundation = baseFoundation();
    const forward = squareDay(foundation, [0, 1, 2]);
    const reverse = squareDay(foundation, [2, 1, 0]);

    expect(reverse).toEqual(forward);
    expect(presenceIndex(foundation, reverse)).toEqual(presenceIndex(foundation, forward));
    expect(JSON.stringify(reverse)).toBe(JSON.stringify(forward));
  });

  it("given a planned visits state when parsing its JSON round trip then the state is accepted", () => {
    const plan = workshopPlan();
    const raw: unknown = JSON.parse(JSON.stringify(plan.visits));

    expect(parseVillageVisits(raw, plan.foundation)).toEqual({ ok: true, value: plan.visits });
  });

  it("given an unsupported visits version when parsing then it is UNSUPPORTED_VISITS_VERSION", () => {
    const plan = workshopPlan();

    expect(parseVillageVisits({ ...plan.visits, formatVersion: 2 }, plan.foundation)).toMatchObject(
      {
        ok: false,
        error: { code: "UNSUPPORTED_VISITS_VERSION" },
      },
    );
  });

  it("given presentation text in the visits document when parsing then it is INVALID_VISITS", () => {
    const plan = workshopPlan();

    expect(
      parseVillageVisits({ ...plan.visits, description: "not canonical state" }, plan.foundation),
    ).toMatchObject({
      ok: false,
      error: { code: "INVALID_VISITS" },
    });
  });
});
