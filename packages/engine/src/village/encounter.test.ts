import { describe, expect, it } from "vitest";

import {
  arrival,
  charge,
  decidedChat,
  decidedOf,
  ENCOUNTER_BASE,
  nineResidentMeeting,
  nineResidentSecondMeeting,
  oneTickReference,
  openSilentEncounter,
  openTwoResidentEncounter,
  parityRuns,
  runUntilExit,
  TAKE_TURN,
  threeCharacterScene,
  twoCharacterScene,
  twoResidentMeeting,
  urgency,
  WHISPER,
  CHAT,
} from "../../test/support/village-encounter.ts";
import { errorOf, valueOf } from "../../test/support/cast.ts";
import { PRESETS, idOf } from "../../test/support/scene.ts";
import { factId, residentId } from "../../test/support/village-foundation.ts";
import { createSlice, endSlice } from "../continuity/index.ts";
import type { EngineInput } from "../scene/input.ts";
import { instant } from "../../test/support/village.ts";
import { projectVillageArchive } from "./archive.ts";
import { advanceEncounter } from "./encounter-advance.ts";
import { checkEncounter, decideEncounter, openEncounter } from "./encounter.ts";
import { encounterResidentOf, projectEncounterParticipants } from "./encounter-projection.ts";
import { parseEncounterExternalEvents } from "./encounter-schema.ts";
import { meetingsOfResident, presenceOfResidentAt } from "./visits-query.ts";

/** A slice with characters 0 and 1 present and character 2 frozen in the offstage cast. */
function sceneWithOffstage() {
  const campaign = valueOf(endSlice(threeCharacterScene(), { hours: 1, together: [] }));
  return valueOf(
    createSlice(
      PRESETS,
      campaign,
      {
        place: "social_interior",
        weather: "clear",
        startMinute: 1200,
        participants: [idOf(0), idOf(1)],
      },
      23,
    ),
  );
}

describe("projectEncounterParticipants (LAR-03)", () => {
  it("given nine present residents and a meeting of eight when projecting then the ninth is a visible observer with its agenda kept", () => {
    const setup = nineResidentMeeting([0, 1, 2, 3, 4, 5, 6, 7]);
    const projected = valueOf(
      projectEncounterParticipants(setup.foundation, setup.visits, {
        meetingId: setup.meetingId,
        at: instant(ENCOUNTER_BASE + 10),
      }),
    );

    expect(projected.groups).toStrictEqual({
      attention: [0, 1, 2, 3, 4, 5, 6, 7],
      present: [0, 1, 2, 3, 4, 5, 6, 7, 8],
      cast: [0, 1, 2, 3, 4, 5, 6, 7],
      castOverflow: [],
      observers: [8],
      allowed: [0, 1, 2, 3, 4, 5, 6, 7, 8],
    });
    expect(projected.policy.castLimit).toBe(8);
  });

  it("given nine attentive residents when projecting then the cast is cut at eight and the ninth stays in the visible overflow and in another meeting", () => {
    const setup = nineResidentMeeting([0, 1, 2, 3, 4, 5, 6, 7, 8]);
    const projected = valueOf(
      projectEncounterParticipants(setup.foundation, setup.visits, {
        meetingId: setup.meetingId,
        at: instant(ENCOUNTER_BASE + 10),
      }),
    );
    const second = nineResidentSecondMeeting();
    const secondProjection = valueOf(
      projectEncounterParticipants(second.foundation, second.visits, {
        meetingId: second.meetingId,
        at: instant(ENCOUNTER_BASE + 55),
      }),
    );

    expect(projected.groups.cast).toStrictEqual([0, 1, 2, 3, 4, 5, 6, 7]);
    expect(projected.groups.castOverflow).toStrictEqual([8]);
    expect(projected.groups.attention).toStrictEqual([0, 1, 2, 3, 4, 5, 6, 7, 8]);
    expect(projected.groups.observers).toStrictEqual([]);
    expect(meetingsOfResident(setup.visits, residentId(8)).map((entry) => entry.eventId)).toContain(
      setup.meetingId,
    );
    expect(secondProjection.groups.cast).toStrictEqual([8]);
    expect(
      presenceOfResidentAt(
        second.foundation,
        second.visits,
        residentId(8),
        instant(ENCOUNTER_BASE + 55),
      ),
    ).not.toBeNull();
  });

  it("given a meeting outside its interval or unknown when projecting then it is refused with the typed code", () => {
    const setup = twoResidentMeeting();

    expect(
      errorOf(
        projectEncounterParticipants(setup.foundation, setup.visits, {
          meetingId: setup.meetingId,
          at: instant(ENCOUNTER_BASE + 20_000),
        }),
      ).code,
    ).toBe("OUTSIDE_MEETING");
    expect(
      errorOf(
        projectEncounterParticipants(setup.foundation, setup.visits, {
          meetingId: factId(999),
          at: instant(ENCOUNTER_BASE + 10),
        }),
      ).code,
    ).toBe("UNKNOWN_MEETING");
  });
});

describe("openEncounter (LAR-03)", () => {
  it("given a scene whose cast differs from the projected cast when opening then it is INVALID_CAST", () => {
    const setup = twoResidentMeeting();
    const failed = errorOf(
      openEncounter({
        foundation: setup.foundation,
        visits: setup.visits,
        meetingId: setup.meetingId,
        at: instant(ENCOUNTER_BASE),
        scene: threeCharacterScene(),
      }),
    );

    expect(failed.code).toBe("INVALID_CAST");
  });

  it("given a valid scene when opening then the join is at the instant with an empty pending interval", () => {
    const setup = twoResidentMeeting();
    const opened = valueOf(
      openEncounter({
        foundation: setup.foundation,
        visits: setup.visits,
        meetingId: setup.meetingId,
        at: instant(ENCOUNTER_BASE),
        scene: twoCharacterScene(),
      }),
    );

    expect(opened.instant).toBe(ENCOUNTER_BASE);
    expect(opened.nextInstant).toBe(ENCOUNTER_BASE);
    expect(opened.pending).toStrictEqual({ ticks: 0, bodySeconds: 0 });
    expect(opened.decided).toBeNull();
    expect(encounterResidentOf(opened.projection, idOf(0))).toBe(0);
    expect(valueOf(checkEncounter(opened))).toBe(opened);
  });
});

describe("decideEncounter and advanceEncounter (LAR-03)", () => {
  it("given a whisper emitted before a third resident enters when advancing then the third never becomes a retroactive listener", () => {
    const setup = twoResidentMeeting();
    const encounter = openTwoResidentEncounter();
    const waiting = valueOf(decideEncounter(encounter, TAKE_TURN));
    const decided = valueOf(
      decideEncounter(waiting.encounter, { kind: "PLAYER_ACT", act: WHISPER }),
    );
    const whisper = decidedOf(decided.encounter);
    const advanced = valueOf(
      advanceEncounter(decided.encounter, {
        events: [arrival(20, ENCOUNTER_BASE + 6, 2)],
      }),
    );
    const projectionOfEntrant = valueOf(
      projectVillageArchive(advanced.encounter.archive, {
        observer: { kind: "RESIDENT", resident: residentId(2) },
        at: instant(ENCOUNTER_BASE + 20),
      }),
    );
    const projectionOfHearer = valueOf(
      projectVillageArchive(advanced.encounter.archive, {
        observer: { kind: "RESIDENT", resident: residentId(1) },
        at: instant(ENCOUNTER_BASE + 20),
      }),
    );
    const atSix = valueOf(
      projectEncounterParticipants(setup.foundation, setup.visits, {
        meetingId: setup.meetingId,
        at: instant(ENCOUNTER_BASE + 6),
      }),
    );

    expect(whisper.listeners.map((listener) => listener.resident)).toStrictEqual([1]);
    expect(whisper.listeners[0]?.perspective).toBe("DIRECT");
    expect(decided.encounter.pending.ticks).toBe(3);
    expect(decided.encounter.nextInstant).toBe(ENCOUNTER_BASE + 15);
    expect(advanced.encounter.facts.filter((fact) => fact.kind === "EXTERNAL")).toMatchObject([
      { at: ENCOUNTER_BASE + 6, event: { kind: "ARRIVAL", resident: 2 } },
    ]);
    expect(advanced.encounter.facts.find((fact) => fact.kind === "ACT")?.listeners).toStrictEqual(
      whisper.listeners,
    );
    expect(projectionOfEntrant.facts.some((fact) => fact.occurredAt === ENCOUNTER_BASE)).toBe(
      false,
    );
    expect(projectionOfEntrant.facts.some((fact) => fact.occurredAt === ENCOUNTER_BASE + 6)).toBe(
      true,
    );
    expect(projectionOfHearer.facts.some((fact) => fact.occurredAt === ENCOUNTER_BASE)).toBe(true);
    expect(
      advanced.encounter.archive.news.some(
        (news) => news.receipt.resident === 2 && news.occurrence === whisper.archiveFact,
      ),
    ).toBe(false);
    expect(atSix.groups.observers).toStrictEqual([2]);
  });

  it("given a fifteen-second speech interrupted at seven when advancing then the five-second step and the two-second body remainder are kept and the future steps are canceled", () => {
    const decision = decidedChat();
    const decided = decidedOf(decision);
    const advanced = valueOf(
      advanceEncounter(decision, { events: [urgency(30, ENCOUNTER_BASE + 7)] }),
    );
    const reference = oneTickReference(CHAT);

    expect(advanced.outcome).toMatchObject({
      kind: "INTERRUPTED",
      eventId: 30,
      at: ENCOUNTER_BASE + 7,
      executedTicks: 1,
      cancelledTicks: 2,
      bodySeconds: 2,
      ended: false,
    });
    expect(advanced.encounter.instant).toBe(ENCOUNTER_BASE + 7);
    expect(advanced.encounter.nextInstant).toBe(ENCOUNTER_BASE + 7);
    expect(advanced.encounter.pending).toStrictEqual({ ticks: 0, bodySeconds: 2 });
    expect(advanced.encounter.decided?.executedTicks).toBe(1);
    expect(advanced.encounter.scene.tick).toBe(1);
    expect(advanced.encounter.scene).toStrictEqual(reference.state);
    expect(decided.ticks).toBe(3);
    expect(advanced.encounter.facts.find((fact) => fact.kind === "ACT")?.listeners).toStrictEqual(
      decided.listeners,
    );
    expect(advanced.encounter.facts.find((fact) => fact.kind === "EXTERNAL")?.at).toBe(
      ENCOUNTER_BASE + 7,
    );
  });

  it("given an arrival at six and an urgency and a charge at seven when advancing then all are applied once and the deadline keeps its instant", () => {
    const decision = decidedChat();
    const events = [
      charge(41, ENCOUNTER_BASE + 7, 0, 7),
      urgency(40, ENCOUNTER_BASE + 7),
      arrival(39, ENCOUNTER_BASE + 6, 2),
    ];
    const advanced = valueOf(advanceEncounter(decision, { events }));
    const external = advanced.encounter.facts.filter((fact) => fact.kind === "EXTERNAL");
    const charges = advanced.encounter.archive.facts.filter((fact) => fact.kind === "PAYMENT");
    const again = valueOf(advanceEncounter(advanced.encounter, { events }));
    const next = valueOf(
      decideEncounter(advanced.encounter, {
        kind: "SET_CONTROL",
        characterId: idOf(0),
        mode: "AUTO",
      }),
    );
    const nextAdvanced = valueOf(advanceEncounter(next.encounter, { events }));

    expect(advanced.outcome).toMatchObject({
      kind: "INTERRUPTED",
      eventId: 40,
      at: ENCOUNTER_BASE + 7,
      executedTicks: 1,
      cancelledTicks: 2,
      bodySeconds: 2,
    });
    expect(external.map((fact) => ({ at: fact.at, kind: fact.event.kind }))).toStrictEqual([
      { at: ENCOUNTER_BASE + 6, kind: "ARRIVAL" },
      { at: ENCOUNTER_BASE + 7, kind: "URGENCY" },
      { at: ENCOUNTER_BASE + 7, kind: "CHARGE" },
    ]);
    expect(charges).toHaveLength(1);
    expect(charges[0]?.occurredAt).toBe(ENCOUNTER_BASE + 7);
    expect(again.outcome).toStrictEqual({ kind: "IDLE" });
    expect(again.encounter.facts).toHaveLength(advanced.encounter.facts.length);
    expect(again.encounter.archive.facts).toHaveLength(advanced.encounter.archive.facts.length);
    expect(nextAdvanced.encounter.facts.filter((fact) => fact.kind === "EXTERNAL")).toHaveLength(3);
    expect(nextAdvanced.encounter.applied).toHaveLength(3);
  });

  it("given no external event when deciding and advancing then events, draws and state match the legacy step", () => {
    const parity = parityRuns(3);

    expect(parity.steps).toBeGreaterThan(0);
    expect(parity.allMatch).toBe(true);
  });

  it("given nobody above the urge threshold when deciding then the silence is one pending tick and a temporal fact", () => {
    const decided = valueOf(decideEncounter(openSilentEncounter()));
    const advanced = valueOf(advanceEncounter(decided.encounter));

    expect(decidedOf(decided.encounter).kind).toBe("SILENCE");
    expect(decided.encounter.pending.ticks).toBe(1);
    expect(decided.encounter.nextInstant).toBe(ENCOUNTER_BASE + 5);
    expect(decided.encounter.facts.find((fact) => fact.kind === "SILENCE")).toMatchObject({
      kind: "SILENCE",
      at: ENCOUNTER_BASE,
      silentTicks: 1,
    });
    expect(
      decided.encounter.archive.facts.some(
        (fact) => fact.kind === "OBSERVATION" && fact.occurredAt === ENCOUNTER_BASE,
      ),
    ).toBe(true);
    expect(advanced.encounter.scene.tick).toBe(1);
  });

  it("given a character who leaves during the ticks when advancing then the exit is a temporal fact with its resident", () => {
    const run = runUntilExit(40);

    expect(run.exit?.character).toBe(2);
    expect(run.exit?.resident).toBe(2);
    expect(run.steps).toBeGreaterThan(0);
  });

  it("given the same external events in opposite orders when advancing twice then the continuations are identical", () => {
    const first = valueOf(
      advanceEncounter(decidedChat(), {
        events: [
          charge(41, ENCOUNTER_BASE + 7, 0, 7),
          urgency(40, ENCOUNTER_BASE + 7),
          arrival(39, ENCOUNTER_BASE + 6, 2),
        ],
      }),
    );
    const second = valueOf(
      advanceEncounter(decidedChat(), {
        events: [
          arrival(39, ENCOUNTER_BASE + 6, 2),
          urgency(40, ENCOUNTER_BASE + 7),
          charge(41, ENCOUNTER_BASE + 7, 0, 7),
        ],
      }),
    );

    expect(JSON.stringify(second.encounter)).toBe(JSON.stringify(first.encounter));
  });

  it("given an offstage character when the encounter advances then its bonds stay unchanged and the village state is untouched", () => {
    const setup = twoResidentMeeting();
    const scene = sceneWithOffstage().state;
    const offstageBefore = JSON.stringify(scene.offstage);
    const foundationBefore = JSON.stringify(setup.foundation);
    const visitsBefore = JSON.stringify(setup.visits);
    const encounter = valueOf(
      openEncounter({
        foundation: setup.foundation,
        visits: setup.visits,
        meetingId: setup.meetingId,
        at: instant(ENCOUNTER_BASE),
        scene,
      }),
    );
    const decided = valueOf(decideEncounter(encounter));
    const advanced = valueOf(advanceEncounter(decided.encounter));

    expect(JSON.stringify(advanced.encounter.scene.offstage)).toBe(offstageBefore);
    expect(JSON.stringify(setup.foundation)).toBe(foundationBefore);
    expect(JSON.stringify(setup.visits)).toBe(visitsBefore);
  });
});

describe("encounter validation (LAR-03)", () => {
  it("given an external event with an extra field or a conflicting repeat when validating then both are typed refusals", () => {
    const parsed = parseEncounterExternalEvents([
      { kind: "URGENCY", eventId: 1, instant: ENCOUNTER_BASE + 7, extra: true },
    ]);
    const decision = decidedChat();
    const first = valueOf(
      advanceEncounter(decision, { events: [urgency(30, ENCOUNTER_BASE + 7)] }),
    );
    const conflict = errorOf(
      advanceEncounter(first.encounter, {
        events: [urgency(30, ENCOUNTER_BASE + 8)],
      }),
    );
    const past = valueOf(advanceEncounter(decision, { events: [urgency(30, ENCOUNTER_BASE + 7)] }));
    const before = errorOf(
      advanceEncounter(
        { ...past.encounter, instant: instant(ENCOUNTER_BASE + 9) },
        {
          events: [arrival(31, ENCOUNTER_BASE + 6, 2)],
        },
      ),
    );

    expect(parsed.ok).toBe(false);
    expect(conflict.code).toBe("EVENT_CONFLICT");
    expect(before.code).toBe("PAST_EVENT");
  });

  it("given an unsupported continuation or an invalid input when checking then they are typed refusals", () => {
    const completed = valueOf(advanceEncounter(decidedChat()));
    const unsupported = errorOf(checkEncounter({ ...completed.encounter, formatVersion: 2 as 1 }));
    const invalidInput = errorOf(
      decideEncounter(completed.encounter, {
        kind: "TAKE_TURN",
        characterId: -1,
      } as unknown as EngineInput),
    );

    expect(unsupported.code).toBe("UNSUPPORTED_ENCOUNTER_VERSION");
    expect(invalidInput.code).toBe("INVALID_INPUT");
  });
});
