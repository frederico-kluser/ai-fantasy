/** Cross references of the LAR-01 opening, with consecutive creation and care facts. */
import { itemAt } from "../domain/lookup.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import { compareBonds } from "./family-graph.ts";
import { parseVillageFoundation } from "./foundation-schema.ts";
import type { KinshipBond, PlaceOfferKind } from "./foundation-types.ts";
import type { ResidentId, VillagePlaceId } from "./ids.ts";
import type { Allocation, HouseholdPlan } from "./population-allocation.ts";

const date = { year: 1, month: 1, day: 1 };
const calendar = {
  epoch: { date, calendarVersion: 1 },
  versions: [
    {
      id: 1,
      validFrom: 0,
      anchor: date,
      months: [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31],
      suppressedBirthday: "NEXT_VALID_DAY",
    },
  ],
};

function offers(knownBy: readonly ResidentId[], kinds: readonly PlaceOfferKind[]) {
  return kinds.map((kind) => ({ kind, knownBy }));
}

function dwelling(home: HouseholdPlan, capacity: number) {
  const allowed = home.child === null ? home.adults : [...home.adults, home.child];
  return {
    id: home.id,
    kind: "HOME",
    privacy: "PRIVATE",
    capacity,
    allowed,
    offers: offers(allowed, ["SHELTER", "MEAL"]),
    occupancy: allowed.map((resident) => ({ resident, from: 0, until: 1 })),
  };
}

function workshop(plan: Allocation, id: VillagePlaceId) {
  const allowed = plan.people.filter((p) => p.workplace === id).map((p) => p.resident);
  return {
    id,
    kind: "WORKSHOP",
    privacy: "RESTRICTED",
    capacity: plan.request.placesPerWorkshop,
    allowed,
    offers: offers(allowed, ["WORK"]),
    occupancy: [],
  };
}

function square(plan: Allocation) {
  const allowed = plan.people.map((p) => p.resident);
  return {
    id: plan.square,
    kind: "SQUARE",
    privacy: "PUBLIC",
    capacity: allowed.length,
    allowed,
    offers: offers(allowed, ["LEISURE", "MEET"]),
    occupancy: [],
  };
}

function bonds(home: HouseholdPlan, count: number): KinshipBond[] {
  const child = home.child;
  if (child === null) return [];
  return home.adults.slice(0, count).map((parent) => ({ kind: "PARENT", child, parent }));
}

function registry(plan: Allocation) {
  const households = plan.homes.map(({ id }) => ({ id, createdBy: id }));
  const places = Array.from({ length: plan.square + 1 }, (_, id) => ({
    id,
    createdBy: households.length + id,
  }));
  const first = households.length + places.length;
  const residents = plan.people.map(({ resident, household, occupation }) => ({
    id: resident,
    createdBy: first + resident,
    bornAt: -itemAt(plan.days, resident) * SECONDS_PER_DAY,
    family: occupation === "CHILD" ? household : null,
    childOrdinal: occupation === "CHILD" ? 1 : null,
  }));
  return {
    epoch: calendar.epoch,
    nextResident: residents.length,
    nextHousehold: households.length,
    nextPlace: places.length,
    nextFact: first + residents.length + plan.request.children,
    households,
    places,
    residents,
  };
}

/** The first listed adult owns the home. The first assigned worker owns the workplace. */
export function foundingPlaces(plan: Allocation) {
  const homes = plan.homes.map((home) => dwelling(home, plan.request.homeCapacity));
  const workshops = plan.workshops.map((id) => workshop(plan, id));
  const titled = [...homes, ...workshops];
  return parseVillageFoundation({
    formatVersion: 1,
    calendar,
    identities: registry(plan),
    households: plan.homes.map(({ id }) => ({ id, home: id })),
    places: [...titled, square(plan)],
    kinship: plan.homes
      .flatMap((home) => bonds(home, plan.request.parentsPerChild))
      .sort(compareBonds),
    residences: plan.people.map(({ resident, household }) => ({ resident, household })),
    ownerships: titled.map((place) => ({ resident: itemAt(place.allowed, 0), place: place.id })),
  });
}
