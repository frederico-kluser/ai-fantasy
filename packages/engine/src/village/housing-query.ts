/**
 * Pure reads of the housing-rights registry (ADR 0048, LAR-05): rights by
 * resident or period, the rights chain of a place, occupancy transitions,
 * knowledge notices, a house summary and the observable situation of a
 * resident who lost housing, including homes with free capacity as alternatives.
 */
import { itemAt } from "../domain/lookup.ts";
import type { Instant } from "./calendar.ts";
import type { VillageFoundation, VillagePlaceRecord } from "./foundation-types.ts";
import {
  activeHousingRights,
  activeRightsAtPlace,
  housingPlaceExists,
  housingResidentExists,
  rightEndAt,
  rightsChainAt,
  sortNumbers,
  sortRightsForChain,
} from "./housing-shared.ts";
import type {
  HouseSummary,
  HousingAlternative,
  HousingRight,
  HousingSituation,
  HousingTransition,
  VillageHousing,
} from "./housing-types.ts";
import type { ResidentId, VillagePlaceId } from "./ids.ts";

/** Active housing rights at an instant, sorted by id. */
export function rightsAt(housing: VillageHousing, at: Instant): readonly HousingRight[] {
  return activeHousingRights(housing, at);
}

/** Active housing rights of one resident at an instant, sorted by id. */
export function rightsOfResident(
  housing: VillageHousing,
  resident: ResidentId,
  at: Instant,
): readonly HousingRight[] {
  return activeHousingRights(housing, at).filter((right) => right.holder === resident);
}

function overlapsPeriod(right: HousingRight, from: Instant, until: Instant | null): boolean {
  if (until !== null && right.from >= until) return false;
  const end = rightEndAt(right);
  return end === null || end > Math.max(from, right.from);
}

/** Rights whose active interval intersects `[from, until)`; null until is open. */
export function rightsInPeriod(
  housing: VillageHousing,
  from: Instant,
  until: Instant | null,
): readonly HousingRight[] {
  if (until !== null && until <= from) return [];
  return housing.rights.filter((right) => overlapsPeriod(right, from, until));
}

/** The rights chain of a place at an instant: title, use, possession, occupancy. */
export function rightsChainOfPlace(
  housing: VillageHousing,
  place: VillagePlaceId,
  at: Instant,
): readonly HousingRight["id"][] {
  return rightsChainAt(housing, place, at);
}

function compareTransitions(first: HousingTransition, second: HousingTransition): number {
  if (first.effectiveAt !== second.effectiveAt) {
    return first.effectiveAt - second.effectiveAt;
  }
  return first.fact - second.fact;
}

/** Transitions with `from <= effectiveAt < until`, sorted by effective date and fact. */
export function transitionsInPeriod(
  housing: VillageHousing,
  from: Instant,
  until: Instant | null,
): readonly HousingTransition[] {
  return housing.transitions
    .filter(
      (transition) =>
        transition.effectiveAt >= from && (until === null || transition.effectiveAt < until),
    )
    .sort(compareTransitions);
}

function touchesOccupancy(housing: VillageHousing, transition: HousingTransition): boolean {
  return [...transition.created, ...transition.ended].some((id) =>
    housing.rights.some((right) => right.id === id && right.kind === "OCCUPANCY"),
  );
}

/** Occupancy transitions that touched one resident, sorted by effective date and fact. */
export function occupancyTransitionsOf(
  housing: VillageHousing,
  resident: ResidentId,
): readonly HousingTransition[] {
  return housing.transitions
    .filter(
      (transition) =>
        transition.residents.includes(resident) && touchesOccupancy(housing, transition),
    )
    .sort(compareTransitions);
}

/** Notices received by one resident, sorted by learned date and fact. */
export function noticesOfResident(
  housing: VillageHousing,
  resident: ResidentId,
): readonly VillageHousing["notices"][number][] {
  return housing.notices
    .filter((notice) => notice.resident === resident)
    .sort((first, second) =>
      first.learnedAt === second.learnedAt
        ? first.fact - second.fact
        : first.learnedAt - second.learnedAt,
    );
}

/** Owner, occupants, active rights, cost and capacity of one house, or null. */
export function houseSummary(
  foundation: VillageFoundation,
  housing: VillageHousing,
  place: VillagePlaceId,
  at: Instant,
): HouseSummary | null {
  if (!housingPlaceExists(foundation, place)) return null;
  const record = itemAt(foundation.places, place);
  const active = activeRightsAtPlace(housing, place, at);
  const owner = active.find((right) => right.kind === "TITLE")?.holder ?? null;
  const occupants = sortNumbers([
    ...new Set(active.filter((right) => right.kind === "OCCUPANCY").map((right) => right.holder)),
  ]);
  const cost = housing.costs.find((entry) => entry.place === place)?.amount ?? 0;
  return { place, capacity: record.capacity, cost, owner, occupants, rights: active };
}

function homeAlternative(
  housing: VillageHousing,
  place: VillagePlaceRecord,
  at: Instant,
  homes: readonly VillagePlaceId[],
): HousingAlternative | null {
  if (place.kind !== "HOME") return null;
  const active = activeRightsAtPlace(housing, place.id, at);
  const occupied = active.filter((right) => right.kind === "OCCUPANCY").length;
  const free = place.capacity - occupied;
  if (free <= 0 || homes.includes(place.id)) return null;
  const owner = active.find((right) => right.kind === "TITLE")?.holder ?? null;
  const cost = housing.costs.find((entry) => entry.place === place.id)?.amount ?? 0;
  return { place: place.id, capacity: place.capacity, free, cost, owner };
}

function homeAlternatives(
  foundation: VillageFoundation,
  housing: VillageHousing,
  at: Instant,
  homes: readonly VillagePlaceId[],
): readonly HousingAlternative[] {
  return foundation.places
    .map((place) => homeAlternative(housing, place, at, homes))
    .filter((alternative): alternative is HousingAlternative => alternative !== null);
}

/**
 * Observable situation of one resident: whether they are housed, their
 * current homes, active rights and every other home with free capacity at the
 * instant. An unknown resident returns null; a resident without occupancy
 * remains in the identity registry and is reported as unhoused.
 */
export function housingSituation(
  foundation: VillageFoundation,
  housing: VillageHousing,
  resident: ResidentId,
  at: Instant,
): HousingSituation | null {
  if (!housingResidentExists(foundation, resident)) return null;
  const rights = sortRightsForChain(
    activeHousingRights(housing, at).filter((right) => right.holder === resident),
  );
  const occupancies = rights.filter((right) => right.kind === "OCCUPANCY");
  const houses = sortNumbers([...new Set(occupancies.map((right) => right.place))]);
  const alternatives = homeAlternatives(foundation, housing, at, houses);
  return {
    resident,
    housed: occupancies.length > 0,
    houses,
    rights,
    alternatives,
  };
}
