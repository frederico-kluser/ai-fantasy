/**
 * Stable identities of a village campaign (village.md §3.2 and §3.4, ADR 0034,
 * TEM-01). A person, household, place or fact receives a safe integer id at its
 * creation event; the counters only advance and never recycle an id. A resident
 * born in the campaign also records the family and its local child ordinal, and
 * a known birth stores the absolute instant from the campaign epoch. Names,
 * descriptions and other presentation never enter this state.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { validDateShape, type CampaignEpoch, type Instant } from "./calendar.ts";

/** Id of a resident: a safe integer ≥ 0, never recycled. */
export type ResidentId = number & { readonly __brand: "ResidentId" };

/** Id of a household: a safe integer ≥ 0, never recycled. */
export type HouseholdId = number & { readonly __brand: "HouseholdId" };

/** Id of a village place: a safe integer ≥ 0, never recycled. */
export type VillagePlaceId = number & { readonly __brand: "VillagePlaceId" };

/** Id of a village fact: a safe integer ≥ 0, never recycled. */
export type VillageFactId = number & { readonly __brand: "VillageFactId" };

/** An expected failure of the identity registry, as a value. */
export type IdentityError =
  | "UNKNOWN_FACT"
  | "UNKNOWN_HOUSEHOLD"
  | "CREATION_EVENT_CONFLICT"
  | "INVALID_BIRTH_KEY"
  | "CHILD_ORDINAL_TAKEN"
  | "IDENTITY_EXHAUSTED"
  | "INVALID_IDENTITY_REGISTRY";

/** The immutable identity of one resident. */
export interface ResidentIdentity {
  readonly id: ResidentId;
  /** The fact that created the person: founding, birth or arrival. */
  readonly createdBy: VillageFactId;
  /** Absolute birth instant (seconds since the registry epoch), or null when unknown. */
  readonly bornAt: Instant | null;
  /** The family whose local child ordinal this resident received; null outside a birth. */
  readonly family: HouseholdId | null;
  /** Local ordinal of the child in the family, starting at 1; null outside a birth. */
  readonly childOrdinal: number | null;
}

/** The immutable identity of a household. */
export interface HouseholdIdentity {
  readonly id: HouseholdId;
  readonly createdBy: VillageFactId;
}

/** The immutable identity of a place. */
export interface PlaceIdentity {
  readonly id: VillagePlaceId;
  readonly createdBy: VillageFactId;
}

/** Identities of a campaign, with the epoch their instants refer to. */
export interface VillageIdentityRegistry {
  readonly epoch: CampaignEpoch;
  readonly nextResident: number;
  readonly nextHousehold: number;
  readonly nextPlace: number;
  readonly nextFact: number;
  readonly residents: readonly ResidentIdentity[];
  readonly households: readonly HouseholdIdentity[];
  readonly places: readonly PlaceIdentity[];
}

/** A resident registration: creation event, birth data and local child key. */
export interface ResidentRegistration {
  readonly creationEvent: VillageFactId;
  readonly bornAt: Instant | null;
  readonly family: HouseholdId | null;
  readonly childOrdinal: number | null;
}

/** A household or place creation. */
export interface EntityRegistration {
  readonly creationEvent: VillageFactId;
}

/** An empty registry with the campaign epoch and no identities issued. */
export function emptyVillageIdentity(epoch: CampaignEpoch): VillageIdentityRegistry {
  return {
    epoch,
    nextResident: 0,
    nextHousehold: 0,
    nextPlace: 0,
    nextFact: 0,
    residents: [],
    households: [],
    places: [],
  };
}

function nextCounter(
  counter: number,
): Result<{ readonly id: number; readonly next: number }, IdentityError> {
  if (!Number.isSafeInteger(counter) || counter < 0 || counter >= Number.MAX_SAFE_INTEGER) {
    return err("IDENTITY_EXHAUSTED");
  }
  return ok({ id: counter, next: counter + 1 });
}

function factExists(registry: VillageIdentityRegistry, fact: VillageFactId): boolean {
  return Number.isSafeInteger(fact) && fact >= 0 && fact < registry.nextFact;
}

/** Allocates the next fact id; the counter never decreases or recycles. */
export function allocateVillageFact(
  registry: VillageIdentityRegistry,
): Result<
  { readonly registry: VillageIdentityRegistry; readonly id: VillageFactId },
  IdentityError
> {
  const taken = nextCounter(registry.nextFact);
  if (!taken.ok) return err(taken.error);
  return ok({
    registry: { ...registry, nextFact: taken.value.next },
    id: taken.value.id as VillageFactId,
  });
}

/** Registers a household once per creation event. */
export function registerHousehold(
  registry: VillageIdentityRegistry,
  input: EntityRegistration,
): Result<{ readonly registry: VillageIdentityRegistry; readonly id: HouseholdId }, IdentityError> {
  if (!factExists(registry, input.creationEvent)) return err("UNKNOWN_FACT");
  const existing = registry.households.find(({ createdBy }) => createdBy === input.creationEvent);
  if (existing !== undefined) return ok({ registry, id: existing.id });
  const taken = nextCounter(registry.nextHousehold);
  if (!taken.ok) return err(taken.error);
  const id = taken.value.id as HouseholdId;
  const households = [...registry.households, { id, createdBy: input.creationEvent }];
  return ok({ registry: { ...registry, nextHousehold: taken.value.next, households }, id });
}

/** Registers a place once per creation event. */
export function registerPlace(
  registry: VillageIdentityRegistry,
  input: EntityRegistration,
): Result<
  { readonly registry: VillageIdentityRegistry; readonly id: VillagePlaceId },
  IdentityError
> {
  if (!factExists(registry, input.creationEvent)) return err("UNKNOWN_FACT");
  const existing = registry.places.find(({ createdBy }) => createdBy === input.creationEvent);
  if (existing !== undefined) return ok({ registry, id: existing.id });
  const taken = nextCounter(registry.nextPlace);
  if (!taken.ok) return err(taken.error);
  const id = taken.value.id as VillagePlaceId;
  const places = [...registry.places, { id, createdBy: input.creationEvent }];
  return ok({ registry: { ...registry, nextPlace: taken.value.next, places }, id });
}

function birthKeyError(
  registry: VillageIdentityRegistry,
  input: ResidentRegistration,
): IdentityError | null {
  const hasFamily = input.family !== null;
  const hasOrdinal = input.childOrdinal !== null;
  if (hasFamily !== hasOrdinal) return "INVALID_BIRTH_KEY";
  if (input.family === null || input.childOrdinal === null) return null;
  if (!Number.isSafeInteger(input.childOrdinal) || input.childOrdinal < 1)
    return "INVALID_BIRTH_KEY";
  if (!registry.households.some(({ id }) => id === input.family)) return "UNKNOWN_HOUSEHOLD";
  const taken = registry.residents.some(
    ({ family, childOrdinal }) => family === input.family && childOrdinal === input.childOrdinal,
  );
  return taken ? "CHILD_ORDINAL_TAKEN" : null;
}

/**
 * Registers a resident once per creation event, with an optional birth record
 * and its local child key.
 */
export function registerResident(
  registry: VillageIdentityRegistry,
  input: ResidentRegistration,
): Result<{ readonly registry: VillageIdentityRegistry; readonly id: ResidentId }, IdentityError> {
  if (!factExists(registry, input.creationEvent)) return err("UNKNOWN_FACT");
  const existing = registry.residents.find(({ createdBy }) => createdBy === input.creationEvent);
  if (existing !== undefined) {
    const same =
      existing.bornAt === input.bornAt &&
      existing.family === input.family &&
      existing.childOrdinal === input.childOrdinal;
    return same ? ok({ registry, id: existing.id }) : err("CREATION_EVENT_CONFLICT");
  }
  const keyError = birthKeyError(registry, input);
  if (keyError !== null) return err(keyError);
  const taken = nextCounter(registry.nextResident);
  if (!taken.ok) return err(taken.error);
  const id = taken.value.id as ResidentId;
  const identity: ResidentIdentity = {
    id,
    createdBy: input.creationEvent,
    bornAt: input.bornAt,
    family: input.family,
    childOrdinal: input.childOrdinal,
  };
  return ok({
    registry: {
      ...registry,
      nextResident: taken.value.next,
      residents: [...registry.residents, identity],
    },
    id,
  });
}

interface CreatedIdentity {
  readonly id: number;
  readonly createdBy: VillageFactId;
}

function collectionValid(
  items: readonly CreatedIdentity[],
  next: number,
  factCount: number,
): boolean {
  if (items.length !== next) return false;
  const events = new Set<number>();
  for (const [index, item] of items.entries()) {
    if (item.id !== index) return false;
    if (
      !Number.isSafeInteger(item.createdBy) ||
      item.createdBy < 0 ||
      item.createdBy >= factCount
    ) {
      return false;
    }
    if (events.has(item.createdBy)) return false;
    events.add(item.createdBy);
  }
  return true;
}

function birthKeyValid(
  families: ReadonlySet<number>,
  ordinals: Set<string>,
  family: number,
  childOrdinal: number,
): boolean {
  if (!Number.isSafeInteger(childOrdinal) || childOrdinal < 1) return false;
  if (!families.has(family)) return false;
  const key = `${family}:${childOrdinal}`;
  if (ordinals.has(key)) return false;
  ordinals.add(key);
  return true;
}

function birthRecordValid(
  families: ReadonlySet<number>,
  ordinals: Set<string>,
  resident: ResidentIdentity,
): boolean {
  if (resident.bornAt !== null && !Number.isSafeInteger(resident.bornAt)) return false;
  const { family, childOrdinal } = resident;
  if (family === null && childOrdinal === null) return true;
  if (family === null || childOrdinal === null) return false;
  return birthKeyValid(families, ordinals, family, childOrdinal);
}

function birthsValid(registry: VillageIdentityRegistry): boolean {
  const families = new Set(registry.households.map(({ id }) => id));
  const ordinals = new Set<string>();
  return registry.residents.every((resident) => birthRecordValid(families, ordinals, resident));
}

/**
 * Checks a persisted registry: sequential ids, unique creation events, valid
 * child keys and household references, and an epoch that is well formed.
 */
export function checkIdentityRegistry(
  registry: VillageIdentityRegistry,
): Result<VillageIdentityRegistry, IdentityError> {
  const counts = [
    registry.nextResident,
    registry.nextHousehold,
    registry.nextPlace,
    registry.nextFact,
  ];
  if (!counts.every((value) => Number.isSafeInteger(value) && value >= 0)) {
    return err("INVALID_IDENTITY_REGISTRY");
  }
  if (!validDateShape(registry.epoch.date)) return err("INVALID_IDENTITY_REGISTRY");
  if (!Number.isSafeInteger(registry.epoch.calendarVersion) || registry.epoch.calendarVersion < 0) {
    return err("INVALID_IDENTITY_REGISTRY");
  }
  if (!collectionValid(registry.residents, registry.nextResident, registry.nextFact)) {
    return err("INVALID_IDENTITY_REGISTRY");
  }
  if (!collectionValid(registry.households, registry.nextHousehold, registry.nextFact)) {
    return err("INVALID_IDENTITY_REGISTRY");
  }
  if (!collectionValid(registry.places, registry.nextPlace, registry.nextFact)) {
    return err("INVALID_IDENTITY_REGISTRY");
  }
  if (!birthsValid(registry)) return err("INVALID_IDENTITY_REGISTRY");
  return ok(registry);
}
