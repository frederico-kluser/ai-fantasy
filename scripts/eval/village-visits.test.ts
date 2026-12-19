import { describe, expect, it } from "vitest";

import { observeVisits, loadFoundation } from "./village-visits.ts";

describe("village visits scenario (LAR-02)", () => {
  it("given the checked-in family fixture when observing visits then the closed door and coincident commitments are refused", () => {
    const observation = observeVisits(loadFoundation());

    expect(observation.closedDoor).toEqual({
      code: "ENTRY_DENIED",
      resident: 5,
      place: 3,
      stays: 0,
    });
    expect(observation.coincident).toEqual({ code: "AGENDA_CONFLICT", resident: 0, stays: 1 });
  });

  it("given the workshop day when observing the move and the secret then the departed resident gets no later memory", () => {
    const observation = observeVisits(loadFoundation());

    expect(observation.secret).toEqual({
      move: 600,
      arriveAt: 30_600,
      absentAtDeparture: true,
      absentBeforeArrival: true,
      presenceAtArrival: 0,
      workshopAtSecret: [4, 5],
      earlierRecipients: [0, 4, 5],
      secretRecipients: [4, 5],
      departedFacts: [22_000],
      attendeeFacts: [22_000, 31_000],
      archiveFacts: 2,
    });
  });

  it("given the cycle of places and the staggered square when observing meetings then pairs meet and the trio has neither place nor time", () => {
    const observation = observeVisits(loadFoundation());

    expect(observation.cyclic.pairs).toEqual([
      [{ place: 0, from: 30_000, until: 31_000 }],
      [{ place: 3, from: 32_000, until: 33_000 }],
      [{ place: 4, from: 34_000, until: 35_000 }],
    ]);
    expect(observation.cyclic.trio).toEqual([]);
    expect(observation.cyclic.trioCode).toBe("NO_COMMON_PLACE");
    expect(observation.cyclic.attention).toEqual([
      [0, 2],
      [1, 2],
      [0, 1],
    ]);
    expect(observation.staggered).toEqual({
      trioOptions: 0,
      pairMeetings: 1,
      trioCode: "NOT_PRESENT",
      trioResident: 2,
    });
  });

  it("given the same fixture when observing twice then the state, presence index and JSON round trip are deterministic", () => {
    const observation = observeVisits(loadFoundation());

    expect(observation.deterministic).toEqual({
      sameState: true,
      samePresence: true,
      sameJson: true,
      roundTrip: true,
    });
    expect(observeVisits(loadFoundation())).toEqual(observation);
  });
});
