/**
 * Synthetic fixtures of the LAR-03 encounter case: the checked-in two-family
 * foundation, the default local scene, the visits of the square meetings and
 * the typed casts of the fixture. No clock, randomness, network or model is
 * used; every id and instant is synthetic.
 */
import { readFileSync } from "node:fs";

import {
  advanceEncounter,
  allocateVillageFact,
  createScene,
  decideEncounter,
  emptyVillageVisits,
  loadPresets,
  parseEncounterExternalEvents,
  parseVillageFoundation,
  planMeeting,
  planStay,
  registerResident,
  toBp,
  type AccountId,
  type ActLabel,
  type CharacterId,
  type EncounterDecisionResult,
  type EncounterState,
  type EngineInput,
  type Instant,
  type OperationId,
  type Presets,
  type Result,
  type ResidentId,
  type VillageFactId,
  type VillageFoundation,
  type VillagePlaceId,
  type VillageVisits,
} from "@ai-fantasy/engine";

const FIXTURE_URL = new URL("../../eval/village/foundation/two-families.json", import.meta.url);

/** First instant after the initial home occupancy of the fixture (25,200 s). */
export const BASE = 25_200;

/** The square place of the two-family fixture. */
export const SQUARE = 4;

/** End of the test meetings and stays. */
export const STAY_END = BASE + 20_000;

export function must<T, E>(result: Result<T, E>): T {
  if (!result.ok) throw new Error(`unexpected failure: ${JSON.stringify(result.error)}`);
  return result.value;
}

export function instantOf(value: number): Instant {
  // Campaign instants are non-negative safe integers in this fixture.
  return value as Instant;
}

export function factOf(value: number): VillageFactId {
  // Fixture event ids are small non-negative integers.
  return value as VillageFactId;
}

export function residentOf(value: number): ResidentId {
  // Fixture resident ids are small non-negative integers.
  return value as ResidentId;
}

export function placeOf(value: number): VillagePlaceId {
  // Fixture place ids are small non-negative integers.
  return value as VillagePlaceId;
}

export function characterOf(value: number): CharacterId {
  // Fixture character ids are small non-negative integers.
  return value as CharacterId;
}

export function accountOf(value: number): AccountId {
  // The ledger fixture uses small integer accounts.
  return value as AccountId;
}

export function operationOf(value: number): OperationId {
  // The ledger fixture uses small integer operations.
  return value as OperationId;
}

export const TAKE_TURN: EngineInput = { kind: "TAKE_TURN", characterId: characterOf(0) };
export const WHISPER: ActLabel = {
  act: "CHAT",
  tone: "NEUTRAL",
  targets: [characterOf(1)],
  topic: { type: "SMALL_TALK" },
  intensity: toBp(5000),
  volume: "WHISPER",
  isFalse: false,
};
export const CHAT: ActLabel = { ...WHISPER, volume: "NORMAL" };

/** Parsed checked-in foundation. */
export function loadFoundation(): VillageFoundation {
  return must(parseVillageFoundation(JSON.parse(readFileSync(FIXTURE_URL, "utf8")) as unknown));
}

/** The default presets loaded once per call. */
export function presets(): Presets {
  return must(loadPresets());
}

/** The two-character local scene with the player controlling character 0. */
export function twoCharacterScene(loaded: Presets) {
  return must(
    createScene(loaded, {
      seeds: { castSeed: 11, sceneSeed: 23 },
      cast: {
        characters: [
          { archetype: "protector", identity: { name: "A" } },
          { archetype: "bohemian", identity: { name: "B" } },
        ],
        bonds: [{ a: 0, b: 1, archetype: "old_friends" }],
      },
      place: "social_interior",
      weather: "clear",
      startMinute: 1200,
      positions: [
        { x: 3, y: 1 },
        { x: 4, y: 1 },
      ],
      player: 0,
      control: "MANUAL",
    }),
  ).state;
}

/** The three-character local scene with no player. */
export function threeCharacterScene(loaded: Presets) {
  return must(
    createScene(loaded, {
      seeds: { castSeed: 11, sceneSeed: 23 },
      cast: {
        characters: [
          { archetype: "protector", identity: { name: "A" } },
          { archetype: "bohemian", identity: { name: "B" } },
          { archetype: "merchant", identity: { name: "C" } },
        ],
        bonds: [
          { a: 0, b: 1, archetype: "old_friends" },
          { a: 1, b: 2, archetype: "acquaintances" },
        ],
      },
      place: "social_interior",
      weather: "clear",
      startMinute: 1200,
    }),
  ).state;
}

/** Plans one square stay of a resident. */
export function stay(
  foundation: VillageFoundation,
  visits: VillageVisits,
  event: number,
  resident: number,
  span: readonly [number, number],
): VillageVisits {
  return must(
    planStay(foundation, visits, {
      eventId: factOf(event),
      resident: residentOf(resident),
      place: placeOf(SQUARE),
      activity: "LEISURE",
      from: instantOf(span[0]),
      until: instantOf(span[1]),
    }),
  ).visits;
}

/** Plans one square meeting over an explicit attention set. */
export function meeting(
  foundation: VillageFoundation,
  visits: VillageVisits,
  event: number,
  attention: readonly number[],
  span: readonly [number, number],
): VillageVisits {
  return must(
    planMeeting(foundation, visits, {
      eventId: factOf(event),
      place: placeOf(SQUARE),
      from: instantOf(span[0]),
      until: instantOf(span[1]),
      attention: attention.map(residentOf),
    }),
  ).visits;
}

/** Residents 0 and 1 sit at the square; resident 2 arrives at second 6 of the meeting. */
export function twoResidentVisits(foundation: VillageFoundation): {
  readonly visits: VillageVisits;
  readonly meetingId: VillageFactId;
} {
  let visits = emptyVillageVisits();
  visits = stay(foundation, visits, 10, 0, [BASE, STAY_END]);
  visits = stay(foundation, visits, 11, 1, [BASE, STAY_END]);
  visits = stay(foundation, visits, 12, 2, [BASE + 6, STAY_END]);
  visits = meeting(foundation, visits, 13, [0, 1], [BASE, STAY_END]);
  return { visits, meetingId: factOf(13) };
}

/** The foundation with one more resident (id 8) admitted to the square. */
export function nineResidentFoundation(foundation: VillageFoundation): VillageFoundation {
  const allocated = must(allocateVillageFact(foundation.identities));
  const registered = must(
    registerResident(allocated.registry, {
      creationEvent: allocated.id,
      bornAt: null,
      family: null,
      childOrdinal: null,
    }),
  );
  const square = foundation.places.find((place) => place.id === placeOf(SQUARE));
  if (square === undefined) throw new Error("the fixture has no square");
  return {
    ...foundation,
    identities: registered.registry,
    places: foundation.places.map((place) =>
      place.id === placeOf(SQUARE)
        ? { ...square, allowed: [...square.allowed, registered.id] }
        : place,
    ),
  };
}

/** Nine residents present at the square from the base to the end of the meeting. */
export function nineVisits(foundation: VillageFoundation): VillageVisits {
  let visits = emptyVillageVisits();
  for (let resident = 0; resident < 9; resident += 1) {
    visits = stay(foundation, visits, 200 + resident, resident, [BASE, STAY_END]);
  }
  return visits;
}

/** Takes the turn of the player and decides the given act. */
export function decideWith(opened: EncounterState, act: ActLabel): EncounterDecisionResult {
  const waiting = must(decideEncounter(opened, TAKE_TURN));
  return must(decideEncounter(waiting.encounter, { kind: "PLAYER_ACT", act }));
}

/** Parses and advances external events from raw data. */
export function advanceRaw(encounter: EncounterState, raw: unknown) {
  return must(advanceEncounter(encounter, { events: must(parseEncounterExternalEvents(raw)) }));
}
