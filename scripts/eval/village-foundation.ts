/**
 * Reproducible two-family foundation for LAR-01. It reads the canonical
 * document from eval/village/foundation/two-families.json, parses it with the
 * engine schema and observes presence, residence, ownership, entry, offers,
 * occupancy end and an address change that preserves identity. No clock,
 * randomness, network or model is used.
 */
import { readFileSync } from "node:fs";

import {
  canEnterPlace,
  knowsPlaceOffer,
  moveResidence,
  ownedPlacesOfResident,
  parseVillageFoundation,
  presenceOfResident,
  presentResidentsAt,
  residenceOfResident,
  type HouseholdId,
  type Instant,
  type ResidentId,
  type VillageFoundation,
  type VillagePlaceId,
} from "@ai-fantasy/engine";

const FIXTURE_URL = new URL("../../eval/village/foundation/two-families.json", import.meta.url);

function residentId(value: number): ResidentId {
  return value as ResidentId;
}

function householdId(value: number): HouseholdId {
  return value as HouseholdId;
}

function placeId(value: number): VillagePlaceId {
  return value as VillagePlaceId;
}

function instantOf(seconds: number): Instant {
  return seconds as Instant;
}

/** Raw JSON document of the two-family fixture. */
export function loadFixtureRaw(): unknown {
  return JSON.parse(readFileSync(FIXTURE_URL, "utf8"));
}

/** Parses the fixture; an invalid checked-in document throws as a broken fixture. */
export function loadFoundation(): VillageFoundation {
  const parsed = parseVillageFoundation(loadFixtureRaw());
  if (!parsed.ok) throw new Error(`invalid village foundation fixture: ${parsed.error.code}`);
  return parsed.value;
}

/** Presence of each place at the foundation instant zero. */
function presenceRows(
  foundation: VillageFoundation,
): readonly { readonly place: VillagePlaceId; readonly residents: readonly number[] }[] {
  return foundation.places.map((place) => ({
    place: place.id,
    residents: [...presentResidentsAt(foundation, place.id, instantOf(0))],
  }));
}

/** Resident 1 lives in the house owned by resident 0 and owns no place. */
function residentWithoutProperty(foundation: VillageFoundation): {
  readonly resident: ResidentId;
  readonly owned: readonly number[];
  readonly residence: VillagePlaceId | null;
} {
  const resident = residentId(1);
  return {
    resident,
    owned: [...ownedPlacesOfResident(foundation, resident)],
    residence: residenceOfResident(foundation, resident),
  };
}

/** The empty house 2 has no resident, no allowed entry and no known offer. */
function emptyHouse(foundation: VillageFoundation): {
  readonly present: readonly number[];
  readonly allowed: number;
  readonly knowsShelter: boolean;
  readonly occupancy: number;
} {
  const place = placeId(2);
  const record = foundation.places[2];
  return {
    present: [...presentResidentsAt(foundation, place, instantOf(0))],
    allowed: record?.allowed.length ?? 0,
    knowsShelter: knowsPlaceOffer(foundation, residentId(0), place, "SHELTER"),
    occupancy: record?.occupancy.length ?? 0,
  };
}

/** Resident 5 knows the workshop offer without being allowed to enter. */
function workshop(foundation: VillageFoundation): {
  readonly knowsWork: boolean;
  readonly canEnter: boolean;
  readonly workerKnowsWork: boolean;
  readonly workerCanEnter: boolean;
} {
  const place = placeId(3);
  return {
    knowsWork: knowsPlaceOffer(foundation, residentId(5), place, "WORK"),
    canEnter: canEnterPlace(foundation, residentId(5), place),
    workerKnowsWork: knowsPlaceOffer(foundation, residentId(0), place, "WORK"),
    workerCanEnter: canEnterPlace(foundation, residentId(0), place),
  };
}

/** The absent relative 3 keeps a stable id and moves from household 0 to 1. */
function movedRelative(foundation: VillageFoundation): {
  readonly idPreserved: boolean;
  readonly identityRegistryPreserved: boolean;
  readonly residenceBefore: VillagePlaceId | null;
  readonly residenceAfter: VillagePlaceId | null;
  readonly present: boolean;
} {
  const resident = residentId(3);
  const moved = moveResidence(foundation, { resident, household: householdId(1) });
  if (!moved.ok) throw new Error(`residence move failed: ${moved.error.code}`);
  const result = moved.value;
  return {
    idPreserved: result.residence.resident === resident,
    identityRegistryPreserved: result.foundation.identities === foundation.identities,
    residenceBefore: residenceOfResident(foundation, resident),
    residenceAfter: residenceOfResident(result.foundation, resident),
    present: presenceOfResident(result.foundation, resident, instantOf(0)) !== null,
  };
}

/** Observed evidence of the two-family foundation. */
export interface FoundationObservation {
  readonly residents: number;
  readonly households: number;
  readonly places: number;
  readonly kinship: number;
  readonly residences: number;
  readonly ownerships: number;
  readonly presentAtZero: readonly {
    readonly place: VillagePlaceId;
    readonly residents: readonly number[];
  }[];
  readonly withoutProperty: ReturnType<typeof residentWithoutProperty>;
  readonly emptyHouse: ReturnType<typeof emptyHouse>;
  readonly absent: readonly ResidentId[];
  readonly workshop: ReturnType<typeof workshop>;
  readonly occupancyUntil: Instant | null;
  readonly presentAtOccupancyEnd: boolean;
  readonly movedRelative: ReturnType<typeof movedRelative>;
}

/** Builds the reproducible observation of the two-family foundation. */
export function observeFoundation(foundation: VillageFoundation): FoundationObservation {
  const child = residentId(2);
  const presence = presenceOfResident(foundation, child, instantOf(0));
  const until = presence?.until ?? null;
  return {
    residents: foundation.identities.residents.length,
    households: foundation.households.length,
    places: foundation.places.length,
    kinship: foundation.kinship.length,
    residences: foundation.residences.length,
    ownerships: foundation.ownerships.length,
    presentAtZero: presenceRows(foundation),
    withoutProperty: residentWithoutProperty(foundation),
    emptyHouse: emptyHouse(foundation),
    absent: [residentId(3), residentId(7)],
    workshop: workshop(foundation),
    occupancyUntil: until,
    presentAtOccupancyEnd:
      until === null ? false : presenceOfResident(foundation, child, until) !== null,
    movedRelative: movedRelative(foundation),
  };
}

/* v8 ignore start -- @preserve: command entry point, run by node scripts/eval/village-foundation.ts */
if (import.meta.main) {
  console.log(JSON.stringify(observeFoundation(loadFoundation()), null, 2));
}
/* v8 ignore stop -- @preserve */
