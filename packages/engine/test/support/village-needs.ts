/** One adult, a single remaining ration and shared washing and drinking water. */
import { createVillageLedger } from "../../src/village/ledger.ts";
import { positionAtStep } from "../../src/village/life-profile.ts";
import { createVillageLifeState, type LifeSeedResident } from "../../src/village/life.ts";
import {
  advanceVillageNeeds,
  createVillageNeeds,
  type VillageNeedsState,
} from "../../src/village/needs.ts";
import { instant, value } from "./village.ts";
import { accountId, ledgerOpening, resourceId } from "./village-ledgers.ts";
import { routineContext } from "./village-routines.ts";

/** 08:00, after the initial occupancy of the household. */
export const START = 28_800;

export const OPEN = {
  formatVersion: 1,
  resident: 0,
  account: 0,
  currency: 0,
  food: 1,
  water: 2,
  levels: { fatigue: 1000, hunger: 3000, thirst: 2500, hygiene: 2000 },
  charges: [],
};

export const REST = { activity: "REST", place: 0, eventId: 30, until: START + 3600, lead: 0 };
export const EAT = {
  activity: "MEAL",
  place: 0,
  eventId: 31,
  until: START + 60,
  operationId: 20,
  portions: 1,
};
export const DRINK = {
  activity: "DRINK",
  place: 0,
  eventId: 32,
  until: START + 20,
  operationId: 21,
};
export const WASH = { activity: "WASH", place: 0, eventId: 33, until: START + 90, operationId: 22 };
export const SHIFT = {
  activity: "WORK",
  place: 3,
  eventId: 34,
  until: START + 3600,
  payment: { operationId: 23, counterparty: 1, amount: 9 },
};

/** VID-01 supplies the position of every founder. Dated residents keep their actual birth. */
export function needsContext(step = 8) {
  const { foundation, visits } = routineContext();
  const opening = ledgerOpening();
  const ledger = value(
    createVillageLedger(foundation, {
      ...opening,
      resources: [...opening.resources, { resource: resourceId(2), kind: "GOODS" }],
      balances: [
        { account: accountId(0), resource: resourceId(0), amount: 20 },
        { account: accountId(0), resource: resourceId(1), amount: 1 },
        { account: accountId(0), resource: resourceId(2), amount: 2 },
        { account: accountId(1), resource: resourceId(0), amount: 130 },
      ],
    }),
  );
  const residents = foundation.identities.residents.map(({ id, bornAt }): LifeSeedResident =>
    bornAt === null
      ? { resident: id, birth: { certainty: "UNKNOWN" }, position: positionAtStep(step) }
      : { resident: id, birth: { certainty: "EXACT", instant: bornAt } },
  );
  const life = value(
    createVillageLifeState(
      foundation.calendar,
      foundation.identities,
      { residents },
      instant(START),
    ),
  );
  return { foundation, visits, life, ledger };
}

/** Start with explicit deficits instead of altering an active clock. */
export function needsState(levels: Partial<typeof OPEN.levels> = {}) {
  return value(
    createVillageNeeds(needsContext(), { ...OPEN, levels: { ...OPEN.levels, ...levels } }),
  );
}

/** Advance relative to 08:00, keeping every remainder from the previous cut. */
export function through(state: VillageNeedsState, ...seconds: readonly number[]) {
  return seconds.reduce(
    (prior, offset) => value(advanceVillageNeeds(prior, START + offset)),
    state,
  );
}
