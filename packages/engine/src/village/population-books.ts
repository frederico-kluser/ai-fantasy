/** Open the existing rights, kinship, life and accounting books in one revision. */
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import { createVillageFamily, recordFamilyEvents, type FamilyLink } from "./family.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import { createVillageHousing, parseVillageHousingOpening } from "./housing.ts";
import type { VillageFactId } from "./ids.ts";
import { createVillageLedger, parseVillageLedgerFoundation } from "./ledger.ts";
import { createVillageLifeState } from "./life.ts";
import type { Allocation } from "./population-allocation.ts";
import type { PopulationError, VillagePopulation } from "./population-types.ts";

type Books = Pick<VillagePopulation, "life" | "family" | "housing" | "ledger">;

function homeBalances(plan: Allocation, foundation: VillageFoundation) {
  const resources = plan.request.resources;
  return foundation.households.flatMap(({ id: account, home }) => {
    const count = itemAt(foundation.places, home).occupancy.length;
    return [
      { account, resource: 0, amount: itemAt(plan.cash, account) },
      { account, resource: 4, amount: resources.foodPerPerson * count },
      { account, resource: 5, amount: resources.waterPerPerson * count },
    ];
  });
}

function workshopBalances(plan: Allocation, foundation: VillageFoundation) {
  const { resources, households } = plan.request;
  const owners = foundation.ownerships.slice(households);
  return owners
    .flatMap(({ resident }) => {
      const account = households + resident;
      return [
        { account, resource: 0, amount: resources.cashPerWorkshop },
        { account, resource: 1, amount: resources.grainPerWorkshop },
      ];
    })
    .sort((a, b) => a.account - b.account || a.resource - b.resource);
}

function ledgerOf(plan: Allocation, foundation: VillageFoundation) {
  const households = foundation.households.map(({ id: household }) => ({
    account: household,
    holder: { kind: "HOUSEHOLD", household },
  }));
  const residents = plan.people.map(({ resident }) => ({
    account: households.length + resident,
    holder: { kind: "RESIDENT", resident },
  }));
  const resources = Array.from({ length: 6 }, (_, resource) => ({
    resource,
    kind: resource === 0 ? "CURRENCY" : "GOODS",
  }));
  const opening = parseVillageLedgerFoundation({
    formatVersion: 1,
    accounts: [...households, ...residents],
    resources,
    balances: [...homeBalances(plan, foundation), ...workshopBalances(plan, foundation)],
  });
  return opening.ok ? createVillageLedger(foundation, opening.value) : opening;
}

function careOf(plan: Allocation, foundation: VillageFoundation) {
  const first = foundation.identities.nextFact - plan.request.children;
  const roles: FamilyLink[] = [];
  for (const home of plan.homes) {
    if (home.child !== null)
      roles.push({
        kind: "CARE",
        source: itemAt(home.adults, 0),
        target: home.child,
        fact: (first + roles.length) as VillageFactId,
        at: 0 as Instant,
      });
  }
  return roles;
}

function peopleOf(
  plan: Allocation,
  foundation: VillageFoundation,
): Result<Pick<Books, "life" | "family">, PopulationError> {
  const { identities, calendar, kinship } = foundation;
  const residents = identities.residents.map(({ id: resident, bornAt }) => ({
    resident,
    birth: {
      certainty: "EXACT" as const,
      instant: bornAt as Instant,
    },
  }));
  const life = createVillageLifeState(calendar, identities, { residents }, 0 as Instant);
  if (!life.ok) return err({ code: "INVALID_LIFE", field: life.error.code });
  const seed = createVillageFamily(life.value, { key: plan.request.key, ancestry: kinship });
  if (!seed.ok) return err({ code: "INVALID_FAMILY", field: seed.error.code });
  const family = recordFamilyEvents(life.value, seed.value, careOf(plan, foundation));
  if (!family.ok) return err({ code: "INVALID_FAMILY", field: family.error.code });
  return ok({ life: life.value, family: family.value });
}

/** Reject an inconsistent book before publishing any part of the opening. */
export function foundingBooks(
  plan: Allocation,
  foundation: VillageFoundation,
): Result<Books, PopulationError> {
  const people = peopleOf(plan, foundation);
  if (!people.ok) return people;
  const costs = foundation.households.map(({ home: place }) => ({
    place,
    amount: plan.request.resources.costPerHome,
  }));
  const raw = parseVillageHousingOpening({ formatVersion: 1, costs });
  if (!raw.ok) return err({ code: "INVALID_HOUSING", field: raw.error.code });
  const housing = createVillageHousing(foundation, raw.value);
  if (!housing.ok) return err({ code: "INVALID_HOUSING", field: housing.error.code });
  const ledger = ledgerOf(plan, foundation);
  if (!ledger.ok) return err({ code: "INVALID_LEDGER", field: ledger.error.code });
  return ok({ ...people.value, housing: housing.value, ledger: ledger.value });
}
