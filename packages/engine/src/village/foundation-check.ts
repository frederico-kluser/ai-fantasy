/**
 * Semantic validation of a village foundation (ADR 0040, LAR-01). The shape is
 * checked by the schema; here the canonical order, the references of every
 * initial bond, the capacity of residences and simultaneous occupancy, and the
 * acyclicity of parentage are checked. A failure is a typed value naming the
 * offending bond.
 */
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { checkCalendarSet } from "./calendar-check.ts";
import {
  PLACE_OFFER_KINDS,
  type FoundationError,
  type PlaceOffer,
  type PlaceOccupancy,
  type VillageFoundation,
  type VillagePlaceRecord,
} from "./foundation-types.ts";
import {
  foundationFailure,
  householdExists,
  placeExists,
  residentExists,
  sameEpoch,
} from "./foundation-shared.ts";
import type { HouseholdRecord, KinshipBond, ResidenceBond } from "./foundation-types.ts";
import { checkIdentityRegistry, type ResidentId } from "./ids.ts";

function foundationBasicsFailure(foundation: VillageFoundation): FoundationError | null {
  if (!checkCalendarSet(foundation.calendar).ok) {
    return foundationFailure("INVALID_FOUNDATION", { field: "calendar" });
  }
  if (!checkIdentityRegistry(foundation.identities).ok) {
    return foundationFailure("INVALID_FOUNDATION", { field: "identities" });
  }
  if (!sameEpoch(foundation.calendar.epoch, foundation.identities.epoch)) {
    return foundationFailure("INVALID_FOUNDATION", { field: "epoch" });
  }
  return null;
}

function placeBasicsFailure(place: VillagePlaceRecord, index: number): FoundationError | null {
  if (place.id !== index) {
    return foundationFailure("INVALID_FOUNDATION", { field: "places" });
  }
  if (!Number.isSafeInteger(place.capacity) || place.capacity < 1) {
    return foundationFailure("INVALID_PLACE", { field: "capacity", place: place.id });
  }
  return null;
}

function accessFailure(
  foundation: VillageFoundation,
  place: VillagePlaceRecord,
): FoundationError | null {
  let previous = -1;
  for (const resident of place.allowed) {
    if (resident <= previous) {
      return foundationFailure("INVALID_PLACE", { field: "allowed", place: place.id });
    }
    if (!residentExists(foundation, resident)) {
      return foundationFailure("UNKNOWN_RESIDENT", {
        bond: { kind: "ACCESS", resident, place: place.id },
      });
    }
    previous = resident;
  }
  return null;
}

function knownByFailure(
  foundation: VillageFoundation,
  place: VillagePlaceRecord,
  offer: PlaceOffer,
): FoundationError | null {
  let previous = -1;
  for (const resident of offer.knownBy) {
    if (resident <= previous) {
      return foundationFailure("INVALID_PLACE", { field: "offers", place: place.id });
    }
    if (!residentExists(foundation, resident)) {
      return foundationFailure("UNKNOWN_RESIDENT", {
        bond: { kind: "OFFER_KNOWLEDGE", resident, place: place.id, offer: offer.kind },
      });
    }
    previous = resident;
  }
  return null;
}

function offersFailure(
  foundation: VillageFoundation,
  place: VillagePlaceRecord,
): FoundationError | null {
  let previous = -1;
  for (const offer of place.offers) {
    const order = PLACE_OFFER_KINDS.indexOf(offer.kind);
    if (order <= previous) {
      return foundationFailure("INVALID_PLACE", { field: "offers", place: place.id });
    }
    previous = order;
    const failure = knownByFailure(foundation, place, offer);
    if (failure !== null) return failure;
  }
  return null;
}

function occupancyEntryFailure(
  foundation: VillageFoundation,
  place: VillagePlaceRecord,
  entry: PlaceOccupancy,
): FoundationError | null {
  if (!residentExists(foundation, entry.resident)) {
    return foundationFailure("UNKNOWN_RESIDENT", {
      bond: { kind: "OCCUPANCY", resident: entry.resident, place: place.id },
    });
  }
  if (
    !Number.isSafeInteger(entry.from) ||
    !Number.isSafeInteger(entry.until) ||
    entry.from > 0 ||
    entry.until <= 0
  ) {
    return foundationFailure("INVALID_OCCUPANCY", {
      bond: { kind: "OCCUPANCY", resident: entry.resident, place: place.id },
    });
  }
  return null;
}

function occupancyListFailure(
  foundation: VillageFoundation,
  place: VillagePlaceRecord,
): FoundationError | null {
  let previous = -1;
  for (const entry of place.occupancy) {
    if (entry.resident < previous) {
      return foundationFailure("INVALID_OCCUPANCY", { field: "occupancy", place: place.id });
    }
    const failure = occupancyEntryFailure(foundation, place, entry);
    if (failure !== null) return failure;
    previous = entry.resident;
  }
  return null;
}

function presenceFailure(foundation: VillageFoundation): FoundationError | null {
  const seen = new Set<number>();
  for (const place of foundation.places) {
    let count = 0;
    for (const entry of place.occupancy) {
      if (seen.has(entry.resident)) {
        return foundationFailure("PRESENCE_CONFLICT", {
          bond: { kind: "OCCUPANCY", resident: entry.resident, place: place.id },
        });
      }
      seen.add(entry.resident);
      count += 1;
      if (count > place.capacity) {
        return foundationFailure("CAPACITY_EXCEEDED", {
          bond: { kind: "OCCUPANCY", resident: entry.resident, place: place.id },
          place: place.id,
          capacity: place.capacity,
          count,
        });
      }
    }
  }
  return null;
}

function placeFailure(
  foundation: VillageFoundation,
  place: VillagePlaceRecord,
  index: number,
): FoundationError | null {
  return (
    placeBasicsFailure(place, index) ??
    accessFailure(foundation, place) ??
    offersFailure(foundation, place) ??
    occupancyListFailure(foundation, place)
  );
}

function placesFailure(foundation: VillageFoundation): FoundationError | null {
  if (foundation.places.length !== foundation.identities.nextPlace) {
    return foundationFailure("INVALID_FOUNDATION", { field: "places" });
  }
  for (const [index, place] of foundation.places.entries()) {
    const failure = placeFailure(foundation, place, index);
    if (failure !== null) return failure;
  }
  return presenceFailure(foundation);
}

function householdFailure(
  foundation: VillageFoundation,
  household: HouseholdRecord,
  index: number,
): FoundationError | null {
  const bond = { kind: "HOUSEHOLD_HOME", household: household.id, place: household.home } as const;
  if (household.id !== index) {
    return foundationFailure("INVALID_FOUNDATION", { field: "households" });
  }
  if (!placeExists(foundation, household.home)) {
    return foundationFailure("UNKNOWN_PLACE", { bond });
  }
  if (itemAt(foundation.places, household.home).kind !== "HOME") {
    return foundationFailure("INVALID_HOUSEHOLD", {
      bond,
      household: household.id,
      place: household.home,
    });
  }
  return null;
}

function householdsFailure(foundation: VillageFoundation): FoundationError | null {
  if (foundation.households.length !== foundation.identities.nextHousehold) {
    return foundationFailure("INVALID_FOUNDATION", { field: "households" });
  }
  for (const [index, household] of foundation.households.entries()) {
    const failure = householdFailure(foundation, household, index);
    if (failure !== null) return failure;
  }
  return null;
}

function residenceBondFailure(
  foundation: VillageFoundation,
  residence: ResidenceBond,
  counts: Map<number, number>,
): FoundationError | null {
  const bond = {
    kind: "RESIDENCE",
    resident: residence.resident,
    household: residence.household,
  } as const;
  if (!residentExists(foundation, residence.resident)) {
    return foundationFailure("UNKNOWN_RESIDENT", { bond });
  }
  if (!householdExists(foundation, residence.household)) {
    return foundationFailure("UNKNOWN_HOUSEHOLD", { bond });
  }
  const home = itemAt(foundation.households, residence.household).home;
  const count = (counts.get(home) ?? 0) + 1;
  counts.set(home, count);
  const place = itemAt(foundation.places, home);
  if (count > place.capacity) {
    return foundationFailure("CAPACITY_EXCEEDED", {
      bond,
      place: home,
      capacity: place.capacity,
      count,
    });
  }
  return null;
}

function residencesFailure(foundation: VillageFoundation): FoundationError | null {
  let previous = -1;
  const counts = new Map<number, number>();
  for (const residence of foundation.residences) {
    if (residence.resident < previous) {
      return foundationFailure("INVALID_FOUNDATION", { field: "residences" });
    }
    if (residence.resident === previous) {
      return foundationFailure("RESIDENCE_CONFLICT", {
        bond: { kind: "RESIDENCE", resident: residence.resident, household: residence.household },
      });
    }
    previous = residence.resident;
    const failure = residenceBondFailure(foundation, residence, counts);
    if (failure !== null) return failure;
  }
  return null;
}

function kinshipOrderFailure(kinship: readonly KinshipBond[]): FoundationError | null {
  let previousParent = -1;
  let previousChild = -1;
  for (const bond of kinship) {
    const sameParent = bond.parent === previousParent;
    if (bond.parent < previousParent || (sameParent && bond.child < previousChild)) {
      return foundationFailure("INVALID_FOUNDATION", { field: "kinship" });
    }
    if (sameParent && bond.child === previousChild) {
      return foundationFailure("DUPLICATE_BOND", { bond });
    }
    previousParent = bond.parent;
    previousChild = bond.child;
  }
  return null;
}

function kinshipReferenceFailure(
  foundation: VillageFoundation,
  kinship: readonly KinshipBond[],
): FoundationError | null {
  for (const bond of kinship) {
    if (!residentExists(foundation, bond.parent) || !residentExists(foundation, bond.child)) {
      return foundationFailure("UNKNOWN_RESIDENT", { bond });
    }
  }
  return null;
}

/** Whether a proposed parent edge would close an existing parentage path. */
export function reachesResident(
  children: ReadonlyMap<ResidentId, readonly ResidentId[]>,
  from: ResidentId,
  to: ResidentId,
): boolean {
  if (from === to) return true;
  const seen = new Set<ResidentId>([from]);
  const queue: ResidentId[] = [from];
  for (let head = 0; head < queue.length; head += 1) {
    for (const child of children.get(itemAt(queue, head)) ?? []) {
      if (child === to) return true;
      if (seen.has(child)) continue;
      seen.add(child);
      queue.push(child);
    }
  }
  return false;
}

function kinshipCycleFailure(kinship: readonly KinshipBond[]): FoundationError | null {
  const children = new Map<ResidentId, ResidentId[]>();
  for (const bond of kinship) {
    if (reachesResident(children, bond.child, bond.parent)) {
      return foundationFailure("FAMILY_CYCLE", { bond });
    }
    const list = children.get(bond.parent) ?? [];
    list.push(bond.child);
    children.set(bond.parent, list);
  }
  return null;
}

function kinshipFailure(foundation: VillageFoundation): FoundationError | null {
  return (
    kinshipOrderFailure(foundation.kinship) ??
    kinshipReferenceFailure(foundation, foundation.kinship) ??
    kinshipCycleFailure(foundation.kinship)
  );
}

function ownershipFailure(foundation: VillageFoundation): FoundationError | null {
  let previous = -1;
  for (const ownership of foundation.ownerships) {
    const bond = {
      kind: "OWNERSHIP",
      resident: ownership.resident,
      place: ownership.place,
    } as const;
    if (ownership.place < previous) {
      return foundationFailure("INVALID_FOUNDATION", { field: "ownerships" });
    }
    if (ownership.place === previous) {
      return foundationFailure("DUPLICATE_OWNER", { bond });
    }
    previous = ownership.place;
    if (!residentExists(foundation, ownership.resident)) {
      return foundationFailure("UNKNOWN_RESIDENT", { bond });
    }
    if (!placeExists(foundation, ownership.place)) {
      return foundationFailure("UNKNOWN_PLACE", { bond });
    }
  }
  return null;
}

/**
 * Checks the canonical foundation: identity and calendar consistency, place
 * records, household homes, residence and occupancy capacity, parentage without
 * cycles and ownership uniqueness. Returns the same document or the first
 * typed failure naming its bond.
 */
export function checkVillageFoundation(
  foundation: VillageFoundation,
): Result<VillageFoundation, FoundationError> {
  const failure =
    foundationBasicsFailure(foundation) ??
    placesFailure(foundation) ??
    householdsFailure(foundation) ??
    residencesFailure(foundation) ??
    kinshipFailure(foundation) ??
    ownershipFailure(foundation);
  return failure === null ? ok(foundation) : err(failure);
}
