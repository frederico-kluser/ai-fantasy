/**
 * Synthetic two-family foundation and helpers for LAR-01 tests. Every id,
 * instant, capacity and offer is synthetic; no clock, randomness or model is
 * used. The fixture mirrors the reproducible case under eval/village/foundation.
 */
import type { CalendarSet } from "../../src/village/calendar.ts";
import {
  FOUNDATION_FORMAT_VERSION,
  moveResidence,
  type FoundationError,
  type HouseholdRecord,
  type KinshipBond,
  type OwnershipBond,
  type PlaceOccupancy,
  type PlaceOffer,
  type ResidenceBond,
  type ResidenceMoveResult,
  type VillageFoundation,
  type VillagePlaceRecord,
} from "../../src/village/foundation.ts";
import { parseVillageFoundation } from "../../src/village/foundation-schema.ts";
import type {
  HouseholdId,
  ResidentId,
  ResidentIdentity,
  VillageFactId,
  VillageIdentityRegistry,
  VillagePlaceId,
} from "../../src/village/ids.ts";
import { instant, referenceCalendar, value } from "./village.ts";

/** Branded resident id for fixtures. */
export function residentId(value: number): ResidentId {
  return value as ResidentId;
}

/** Branded household id for fixtures. */
export function householdId(value: number): HouseholdId {
  return value as HouseholdId;
}

/** Branded place id for fixtures. */
export function placeId(value: number): VillagePlaceId {
  return value as VillagePlaceId;
}

/** Branded fact id for fixtures. */
export function factId(value: number): VillageFactId {
  return value as VillageFactId;
}

/** A parentage bond. */
export function parentOf(parent: number, child: number): KinshipBond {
  return { kind: "PARENT", parent: residentId(parent), child: residentId(child) };
}

/** A residence bond. */
export function residenceOf(resident: number, household: number): ResidenceBond {
  return { resident: residentId(resident), household: householdId(household) };
}

/** An ownership bond. */
export function ownershipOf(resident: number, place: number): OwnershipBond {
  return { resident: residentId(resident), place: placeId(place) };
}

/** An occupancy interval. */
export function occupancyOf(resident: number, from: number, until: number): PlaceOccupancy {
  return { resident: residentId(resident), from: instant(from), until: instant(until) };
}

/** Birth instant and birth household of each resident, in id order. */
const RESIDENT_BIRTHS: readonly (readonly [number | null, number | null])[] = [
  [null, null],
  [null, null],
  [-31_536_000, 0],
  [null, null],
  [null, null],
  [null, null],
  [-25_920_000, 1],
  [null, null],
];

function residentIdentities(): readonly ResidentIdentity[] {
  return RESIDENT_BIRTHS.map(([bornAt, family], index) => ({
    id: residentId(index),
    createdBy: factId(index + 7),
    bornAt: bornAt === null ? null : instant(bornAt),
    family: family === null ? null : householdId(family),
    childOrdinal: family === null ? null : 1,
  }));
}

function identityRegistry(calendar: CalendarSet): VillageIdentityRegistry {
  return {
    epoch: calendar.epoch,
    nextResident: 8,
    nextHousehold: 2,
    nextPlace: 5,
    nextFact: 15,
    residents: residentIdentities(),
    households: [
      { id: householdId(0), createdBy: factId(0) },
      { id: householdId(1), createdBy: factId(1) },
    ],
    places: [
      { id: placeId(0), createdBy: factId(2) },
      { id: placeId(1), createdBy: factId(3) },
      { id: placeId(2), createdBy: factId(4) },
      { id: placeId(3), createdBy: factId(5) },
      { id: placeId(4), createdBy: factId(6) },
    ],
  };
}

function householdRecords(): readonly HouseholdRecord[] {
  return [
    { id: householdId(0), home: placeId(0) },
    { id: householdId(1), home: placeId(1) },
  ];
}

function offer(kind: PlaceOffer["kind"], knownBy: readonly number[]): PlaceOffer {
  return { kind, knownBy: knownBy.map(residentId) };
}

function homePlace(
  id: number,
  capacity: number,
  allowed: readonly number[],
  knownBy: readonly number[],
  occupancy: readonly PlaceOccupancy[],
): VillagePlaceRecord {
  return {
    id: placeId(id),
    kind: "HOME",
    privacy: "PRIVATE",
    capacity,
    allowed: allowed.map(residentId),
    offers: [offer("SHELTER", knownBy)],
    occupancy,
  };
}

function homePlaces(): readonly VillagePlaceRecord[] {
  return [
    homePlace(
      0,
      5,
      [0, 1, 2, 3],
      [0, 1, 2, 3],
      [occupancyOf(0, 0, 21_600), occupancyOf(1, 0, 21_600), occupancyOf(2, 0, 25_200)],
    ),
    homePlace(
      1,
      5,
      [4, 5, 6, 7],
      [4, 5, 6, 7],
      [occupancyOf(4, 0, 21_600), occupancyOf(5, 0, 21_600), occupancyOf(6, 0, 25_200)],
    ),
    homePlace(2, 2, [], [], []),
  ];
}

function workshopPlace(): VillagePlaceRecord {
  return {
    id: placeId(3),
    kind: "WORKSHOP",
    privacy: "RESTRICTED",
    capacity: 2,
    allowed: [0, 4].map(residentId),
    offers: [offer("WORK", [0, 4, 5])],
    occupancy: [],
  };
}

function squarePlace(): VillagePlaceRecord {
  return {
    id: placeId(4),
    kind: "SQUARE",
    privacy: "PUBLIC",
    capacity: 12,
    allowed: [0, 1, 2, 3, 4, 5, 6, 7].map(residentId),
    offers: [offer("LEISURE", [0, 1, 4, 5]), offer("MEET", [0, 1, 2, 3, 4, 5, 6, 7])],
    occupancy: [],
  };
}

function placeRecords(): readonly VillagePlaceRecord[] {
  return [...homePlaces(), workshopPlace(), squarePlace()];
}

/** A valid foundation with two families, an empty house, a workshop and a square. */
export function baseFoundation(): VillageFoundation {
  const calendar = referenceCalendar();
  return {
    formatVersion: FOUNDATION_FORMAT_VERSION,
    calendar,
    identities: identityRegistry(calendar),
    households: [...householdRecords()],
    places: [...placeRecords()],
    kinship: [
      parentOf(0, 2),
      parentOf(1, 2),
      parentOf(3, 0),
      parentOf(4, 6),
      parentOf(5, 6),
      parentOf(7, 4),
    ],
    residences: [
      residenceOf(0, 0),
      residenceOf(1, 0),
      residenceOf(2, 0),
      residenceOf(3, 0),
      residenceOf(4, 1),
      residenceOf(5, 1),
      residenceOf(6, 1),
      residenceOf(7, 1),
    ],
    ownerships: [ownershipOf(0, 0), ownershipOf(4, 1), ownershipOf(4, 3)],
  };
}

/** Replaces fields of one place record. */
export function foundationWithPlace(
  foundation: VillageFoundation,
  place: number,
  change: Partial<Pick<VillagePlaceRecord, "capacity" | "allowed" | "offers" | "occupancy">>,
): VillageFoundation {
  const places = foundation.places.map((current) =>
    current.id === placeId(place) ? { ...current, ...change } : current,
  );
  return { ...foundation, places };
}

/** Sets the capacity of one place. */
export function foundationWithCapacity(
  foundation: VillageFoundation,
  place: number,
  capacity: number,
): VillageFoundation {
  return foundationWithPlace(foundation, place, { capacity });
}

/** A foundation whose square has two absent residents over its capacity. */
export function occupancyCapacityFoundation(): VillageFoundation {
  return foundationWithPlace(baseFoundation(), 4, {
    capacity: 1,
    occupancy: [occupancyOf(3, 0, 1000), occupancyOf(7, 0, 1000)],
  });
}

/** A foundation with the absent resident 3 simultaneously at home and at the square. */
export function presenceConflictFoundation(): VillageFoundation {
  const foundation = baseFoundation();
  const home = foundation.places[0];
  if (home === undefined) throw new Error("base foundation has no home");
  const withHomeOccupancy = foundationWithPlace(foundation, 0, {
    occupancy: [...home.occupancy, occupancyOf(3, 0, 1000)],
  });
  return foundationWithPlace(withHomeOccupancy, 4, {
    occupancy: [occupancyOf(3, 0, 1000)],
  });
}

/** Parses a raw foundation and returns the failure; a valid fixture is a broken test. */
export function foundationError(raw: unknown): FoundationError {
  const parsed = parseVillageFoundation(raw);
  if (parsed.ok) throw new Error("expected a foundation failure");
  return parsed.error;
}

/** Moves a resident and unwraps the result; a refusal is a broken test. */
export function moveOk(
  foundation: VillageFoundation,
  resident: number,
  household: number,
): ResidenceMoveResult {
  return value(
    moveResidence(foundation, {
      resident: residentId(resident),
      household: householdId(household),
    }),
  );
}

/** Moves a resident and returns the typed failure. */
export function moveError(
  foundation: VillageFoundation,
  resident: number,
  household: number,
): FoundationError {
  const moved = moveResidence(foundation, {
    resident: residentId(resident),
    household: householdId(household),
  });
  if (moved.ok) throw new Error("expected a residence move failure");
  return moved.error;
}
