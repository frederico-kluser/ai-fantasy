/**
 * Synthetic foundations, visits, scenes and external events for the LAR-03
 * encounter tests. Every value is synthetic; the helpers build valid states
 * through the public operations and unwrap a refusal as a broken fixture.
 */
import type { SceneState } from "../../src/scene/state.ts";
import type { EncounterExitFact } from "../../src/village/encounter-types.ts";
import { beginStep, step } from "../../src/scene/step.ts";
import { advanceTick } from "../../src/scene/ticks.ts";
import type { EngineInput } from "../../src/scene/input.ts";
import { advanceEncounter } from "../../src/village/encounter-advance.ts";
import { decideEncounter, openEncounter } from "../../src/village/encounter.ts";
import type {
  EncounterArrival,
  EncounterCharge,
  EncounterDecided,
  EncounterState,
  EncounterUrgency,
} from "../../src/village/encounter-types.ts";
import {
  allocateVillageFact,
  registerResident,
  type VillageFoundation,
  type VillageVisits,
  type VillageFactId,
} from "../../src/village/index.ts";
import { aLabel } from "./acts.ts";
import { toBipolarBp, toBp } from "../../src/domain/bp.ts";
import { aCastInput, aBondSpec, valueOf } from "./cast.ts";
import { aSceneState, idOf, withCharacter } from "./scene.ts";
import { instant, value } from "./village.ts";
import { baseFoundation, factId, placeId, residentId } from "./village-foundation.ts";
import { meetingRequest, planMeetingOk, planStays, stayRequest } from "./village-visits.ts";

/** The square place of the two-family fixture. */
export const SQUARE = 4;

/** First instant after the initial home occupancy of the fixture (25,200 s). */
export const ENCOUNTER_BASE = 25_200;

/** Character 0 taking the turn at the legacy decision point. */
export const TAKE_TURN: EngineInput = { kind: "TAKE_TURN", characterId: idOf(0) };

/** A whisper chat to character 1 (three ticks, fifteen seconds). */
export const WHISPER = aLabel({
  act: "CHAT",
  tone: "NEUTRAL",
  targets: [idOf(1)],
  topic: { type: "SMALL_TALK" },
  intensity: toBp(5000),
  volume: "WHISPER",
  isFalse: false,
});

/** A normal chat to character 1 (three ticks, fifteen seconds). */
export const CHAT = aLabel({
  act: "CHAT",
  tone: "NEUTRAL",
  targets: [idOf(1)],
  topic: { type: "SMALL_TALK" },
  intensity: toBp(5000),
  volume: "NORMAL",
  isFalse: false,
});

/** A foundation with one more resident (id 8) admitted to the square. */
export function nineResidentFoundation(): VillageFoundation {
  const base = baseFoundation();
  const fact = value(allocateVillageFact(base.identities));
  const registered = value(
    registerResident(fact.registry, {
      creationEvent: fact.id,
      bornAt: null,
      family: null,
      childOrdinal: null,
    }),
  );
  const square = base.places.find((place) => place.id === placeId(SQUARE));
  if (square === undefined) throw new Error("the fixture has no square");
  return {
    ...base,
    identities: registered.registry,
    places: base.places.map((place) =>
      place.id === placeId(SQUARE)
        ? { ...square, allowed: [...square.allowed, registered.id] }
        : place,
    ),
  };
}

/** Residents 0 and 1 sit at the square; resident 2 arrives at second 6 of the meeting. */
export interface EncounterMeetingSetup {
  readonly foundation: VillageFoundation;
  readonly visits: VillageVisits;
  readonly meetingId: VillageFactId;
}

/** Two attentive residents at the square, with a third arriving at second 6. */
export function twoResidentMeeting(): EncounterMeetingSetup {
  const foundation = baseFoundation();
  const stays = planStays(foundation, [
    stayRequest(10, 0, SQUARE, "LEISURE", [ENCOUNTER_BASE, ENCOUNTER_BASE + 20_000]),
    stayRequest(11, 1, SQUARE, "LEISURE", [ENCOUNTER_BASE, ENCOUNTER_BASE + 20_000]),
    stayRequest(12, 2, SQUARE, "LEISURE", [ENCOUNTER_BASE + 6, ENCOUNTER_BASE + 20_000]),
  ]);
  return {
    foundation,
    visits: planMeetingOk(
      foundation,
      stays,
      meetingRequest(13, SQUARE, ENCOUNTER_BASE, ENCOUNTER_BASE + 20_000, [0, 1]),
    ),
    meetingId: factId(13),
  };
}

/** One meeting of the nine residents at the square, from the base to the base plus 20,000 s. */
export function nineResidentMeeting(attention: readonly number[]): EncounterMeetingSetup {
  const foundation = nineResidentFoundation();
  const stays = planStays(
    foundation,
    Array.from({ length: 9 }, (_, resident) =>
      stayRequest(200 + resident, resident, SQUARE, "LEISURE", [
        ENCOUNTER_BASE,
        ENCOUNTER_BASE + 20_000,
      ]),
    ),
  );
  const meeting = planMeetingOk(
    foundation,
    stays,
    meetingRequest(300, SQUARE, ENCOUNTER_BASE, ENCOUNTER_BASE + 20_000, attention),
  );
  return { foundation, visits: meeting, meetingId: factId(300) };
}

/** The ninth resident attends a second meeting at the square while the first one runs. */
export function nineResidentSecondMeeting(): EncounterMeetingSetup {
  const first = nineResidentMeeting([0, 1, 2, 3, 4, 5, 6, 7]);
  const second = planMeetingOk(
    first.foundation,
    first.visits,
    meetingRequest(301, SQUARE, ENCOUNTER_BASE + 50, ENCOUNTER_BASE + 60, [8]),
  );
  return { foundation: first.foundation, visits: second, meetingId: factId(301) };
}

/** A scene of two friends at adjacent cells, the player controlling character 0. */
export function twoCharacterScene(): SceneState {
  return aSceneState({
    cast: aCastInput(["protector", "bohemian"], [aBondSpec(0, 1, "old_friends")]),
    positions: [
      { x: 3, y: 1 },
      { x: 4, y: 1 },
    ],
    player: 0,
    control: "MANUAL",
  });
}

/** A scene of three characters with no player, used for the legacy step parity. */
export function threeCharacterScene(): SceneState {
  return aSceneState();
}

function zeroEmotions() {
  const zero = toBp(0);
  return {
    joy: zero,
    sadness: zero,
    fear: zero,
    anger: zero,
    disgust: zero,
    surprise: zero,
    shame: zero,
    guilt: zero,
    jealousy: zero,
    boredom: zero,
  };
}

function zeroDeficits() {
  const zero = toBp(0);
  return {
    physical_relief: zero,
    physical_safety: zero,
    material_security: zero,
    predictability: zero,
    company: zero,
    recognition: zero,
    dignity: zero,
    influence: zero,
    curiosity: zero,
    purpose: zero,
    fun: zero,
  };
}

function zeroBody() {
  const zero = toBp(0);
  return {
    fatigue: zero,
    hunger: zero,
    thirst: zero,
    bladder: zero,
    pain: zero,
    intoxication: zero,
    thermal: toBipolarBp(0),
  };
}

/** Three unsociable characters without needs or pressure: nobody passes the urge threshold. */
export function silentScene(): SceneState {
  const scene = threeCharacterScene();
  const emotions = zeroEmotions();
  const deficits = zeroDeficits();
  const directed = { intimacy: [], desire: [], care: [], justice: [] };
  const body = zeroBody();
  return {
    ...scene,
    characters: scene.characters.map((character) => ({
      ...character,
      traits: { ...character.traits, sociability: toBipolarBp(-10000) },
      tendencies: { ...character.tendencies, sociability: toBipolarBp(0) },
      emotions,
      drives: { ...character.drives, deficits, directed },
      body,
    })),
  };
}

/** An encounter on the three-resident meeting at the base instant, with the silent scene. */
export function openSilentEncounter(): EncounterState {
  const foundation = baseFoundation();
  const stays = planStays(
    foundation,
    [0, 1, 2].map((resident) =>
      stayRequest(40 + resident, resident, SQUARE, "LEISURE", [
        ENCOUNTER_BASE,
        ENCOUNTER_BASE + 10_000,
      ]),
    ),
  );
  const visits = planMeetingOk(
    foundation,
    stays,
    meetingRequest(50, SQUARE, ENCOUNTER_BASE, ENCOUNTER_BASE + 10_000, [0, 1, 2]),
  );
  return valueOf(
    openEncounter({
      foundation,
      visits,
      meetingId: factId(50),
      at: instant(ENCOUNTER_BASE),
      scene: silentScene(),
    }),
  );
}

/** An encounter of the three-resident meeting whose character 2 needs the bathroom. */
function exitEncounter(): EncounterState {
  const foundation = baseFoundation();
  const stays = planStays(
    foundation,
    [0, 1, 2].map((resident) =>
      stayRequest(60 + resident, resident, SQUARE, "LEISURE", [
        ENCOUNTER_BASE,
        ENCOUNTER_BASE + 20_000,
      ]),
    ),
  );
  const visits = planMeetingOk(
    foundation,
    stays,
    meetingRequest(70, SQUARE, ENCOUNTER_BASE, ENCOUNTER_BASE + 20_000, [0, 1, 2]),
  );
  const scene = withCharacter(threeCharacterScene(), 2, (character) => ({
    ...character,
    body: { ...character.body, bladder: toBp(9500) },
  }));
  return valueOf(
    openEncounter({
      foundation,
      visits,
      meetingId: factId(70),
      at: instant(ENCOUNTER_BASE),
      scene,
    }),
  );
}

/** Runs the encounter until character 2 leaves, returning the exit fact and the step count. */
export function runUntilExit(count: number): {
  readonly steps: number;
  readonly exit: EncounterExitFact | null;
} {
  let encounter = exitEncounter();
  let exit: EncounterExitFact | null = null;
  let steps = 0;
  for (let index = 0; index < count; index += 1) {
    if (encounter.scene.ended !== null) break;
    const decided = valueOf(decideEncounter(encounter));
    const advanced = valueOf(advanceEncounter(decided.encounter));
    steps += 1;
    const found = advanced.encounter.facts.find(
      (fact): fact is EncounterExitFact => fact.kind === "EXIT",
    );
    encounter = advanced.encounter;
    if (found !== undefined) {
      exit = found;
      break;
    }
  }
  return { steps, exit };
}

/** An encounter opened at the base instant on the two-resident meeting and the two-character scene. */
export function openTwoResidentEncounter(): EncounterState {
  const setup = twoResidentMeeting();
  return valueOf(
    openEncounter({
      foundation: setup.foundation,
      visits: setup.visits,
      meetingId: setup.meetingId,
      at: instant(ENCOUNTER_BASE),
      scene: twoCharacterScene(),
    }),
  );
}

/** The two-resident encounter after the player took the turn and decided the CHAT. */
export function decidedChat(): EncounterState {
  const waiting = valueOf(decideEncounter(openTwoResidentEncounter(), TAKE_TURN));
  return valueOf(decideEncounter(waiting.encounter, { kind: "PLAYER_ACT", act: CHAT })).encounter;
}

/** The decided command of an encounter; a missing decision is a broken fixture. */
export function decidedOf(encounter: EncounterState): EncounterDecided {
  if (encounter.decided === null) throw new Error("expected a decided command");
  return encounter.decided;
}

/** Legacy state after the first tick of the player's act, for the interruption comparison. */
export function oneTickReference(label: ReturnType<typeof aLabel>) {
  const waiting = valueOf(beginStep(twoCharacterScene(), TAKE_TURN));
  if (waiting.kind !== "AWAITING") throw new Error("the player should be awaited");
  const pending = valueOf(beginStep(waiting.state, { kind: "PLAYER_ACT", act: label }));
  if (pending.kind !== "TICKS") throw new Error("the decision should keep ticks pending");
  return advanceTick(pending.state, pending.state.tick, pending.plan);
}

interface ParityStart {
  readonly encounter: EncounterState;
  readonly legacyState: SceneState;
}

function parityStart(): ParityStart {
  const foundation = baseFoundation();
  const stays = planStays(
    foundation,
    [0, 1, 2].map((resident) =>
      stayRequest(40 + resident, resident, SQUARE, "LEISURE", [
        ENCOUNTER_BASE,
        ENCOUNTER_BASE + 10_000,
      ]),
    ),
  );
  const visits = planMeetingOk(
    foundation,
    stays,
    meetingRequest(50, SQUARE, ENCOUNTER_BASE, ENCOUNTER_BASE + 10_000, [0, 1, 2]),
  );
  return {
    encounter: valueOf(
      openEncounter({
        foundation,
        visits,
        meetingId: factId(50),
        at: instant(ENCOUNTER_BASE),
        scene: threeCharacterScene(),
      }),
    ),
    legacyState: threeCharacterScene(),
  };
}

interface ParityStep extends ParityStart {
  readonly match: boolean;
}

function parityStep(start: ParityStart): ParityStep {
  const legacy = valueOf(step(start.legacyState));
  const decided = valueOf(decideEncounter(start.encounter));
  const advanced = valueOf(advanceEncounter(decided.encounter));
  const match =
    JSON.stringify([...decided.events, ...advanced.events]) === JSON.stringify(legacy.events) &&
    JSON.stringify([...decided.draws, ...advanced.draws]) === JSON.stringify(legacy.draws) &&
    JSON.stringify(advanced.encounter.scene) === JSON.stringify(legacy.state);
  return { encounter: advanced.encounter, legacyState: legacy.state, match };
}

/** Compares the encounter loop with the legacy `step` for `count` decisions without events. */
export function parityRuns(count: number): { readonly steps: number; readonly allMatch: boolean } {
  let current = parityStart();
  let steps = 0;
  let allMatch = true;
  for (let index = 0; index < count; index += 1) {
    if (current.legacyState.ended !== null) break;
    const next = parityStep(current);
    if (!next.match) allMatch = false;
    steps += 1;
    current = next;
  }
  return { steps, allMatch };
}

/** An external arrival at `at`. */
export function arrival(eventId: number, at: number, resident: number): EncounterArrival {
  return {
    kind: "ARRIVAL",
    eventId: factId(eventId),
    instant: instant(at),
    resident: residentId(resident),
  };
}

/** An external urgency at `at`. */
export function urgency(eventId: number, at: number): EncounterUrgency {
  return { kind: "URGENCY", eventId: factId(eventId), instant: instant(at) };
}

/** A domestic charge of `amount` at `at`. */
export function charge(
  eventId: number,
  at: number,
  resident: number,
  amount: number,
): EncounterCharge {
  return {
    kind: "CHARGE",
    eventId: factId(eventId),
    instant: instant(at),
    resident: residentId(resident),
    amount,
  };
}
