import { describe, expect, it } from "vitest";

import { loadFoundation, observeEncounters } from "./village-encounters.ts";

describe("village encounters scenario (LAR-03)", () => {
  it("given the two-family fixture when observing the whisper and the entrance then the entrant is not a retroactive listener", () => {
    const observation = observeEncounters(loadFoundation());

    expect(observation.whisper).toEqual({
      listeners: [1],
      pendingTicks: 3,
      nextInstant: 25_215,
      arrivalAt: 25_206,
      entrantSeesWhisper: false,
      hearerSeesWhisper: true,
      observersAtSix: [2],
    });
  });

  it("given a fifteen-second speech interrupted at seven when observing then the five-second step and the two-second body remainder survive", () => {
    const observation = observeEncounters(loadFoundation());

    expect(observation.interruption).toEqual({
      kind: "INTERRUPTED",
      eventId: 30,
      executedTicks: 1,
      cancelledTicks: 2,
      bodySeconds: 2,
      nextInstant: 25_207,
      stateTick: 1,
      pending: { ticks: 0, bodySeconds: 2 },
      actFactAt: 25_200,
    });
  });

  it("given an arrival at six and an urgency and charge at seven when observing then each effect is applied once and the repeat is idle", () => {
    const observation = observeEncounters(loadFoundation());

    expect(observation.simultaneous.external).toEqual([
      { at: 25_206, kind: "ARRIVAL" },
      { at: 25_207, kind: "URGENCY" },
      { at: 25_207, kind: "CHARGE" },
    ]);
    expect(observation.simultaneous.charges).toBe(1);
    expect(observation.simultaneous.applied).toBe(3);
    expect(observation.simultaneous.repeatedOutcome).toBe("IDLE");
    expect(observation.simultaneous.repeatedFacts).toBe(observation.simultaneous.firstFacts);
  });

  it("given nine residents at the square when projecting then the cast is cut at eight without discarding anyone", () => {
    const observation = observeEncounters(loadFoundation());

    expect(observation.nine.observer).toEqual({
      cast: [0, 1, 2, 3, 4, 5, 6, 7],
      observers: [8],
      present: 9,
    });
    expect(observation.nine.overflow).toEqual({
      cast: [0, 1, 2, 3, 4, 5, 6, 7],
      castOverflow: [8],
      attention: 9,
    });
    expect(observation.nine.secondMeetingCast).toEqual([8]);
  });

  it("given no external event when observing the encounter and the legacy step then events, draws and state match", () => {
    const observation = observeEncounters(loadFoundation());

    expect(observation.parity).toEqual({
      steps: 3,
      sameEvents: true,
      sameDraws: true,
      sameState: true,
    });
  });

  it("given the interrupted local scene when the village advances to the external deadline then the village deadline is processed once", () => {
    const observation = observeEncounters(loadFoundation());

    expect(observation.deadline).toEqual({
      instant: 25_207,
      outcome: "REACHED",
      processed: 1,
      issued: 1,
      balance: 13,
    });
    expect(observation.deadline.instant).toBe(observation.interruption.nextInstant);
  });

  it("given the same fixture when observing twice then every field is identical", () => {
    expect(observeEncounters(loadFoundation())).toEqual(observeEncounters(loadFoundation()));
  });
});
