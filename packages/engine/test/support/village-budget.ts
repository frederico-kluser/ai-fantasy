/** Shared domestic account, distinct supplier and real upstream budget records. */
import { emptyVillageArchive } from "../../src/village/archive.ts";
import { formVillageTraits } from "../../src/village/formation.ts";
import { createVillageHousing } from "../../src/village/housing.ts";
import { createVillageLedger, type VillageLedger } from "../../src/village/ledger.ts";
import { chooseVillageLeisure } from "../../src/village/leisure.ts";
import { runVillageMarket } from "../../src/village/market.ts";
import { runVillagePayroll } from "../../src/village/payroll.ts";
import { villageValuesAt } from "../../src/village/values.ts";
import { instant, value } from "./village.ts";
import { placeId, residentId } from "./village-foundation.ts";
import { accountId, ledgerOpening, resourceId } from "./village-ledgers.ts";
import { hobby, hour, ticket } from "./village-leisure.ts";
import { afterHarvest, ask, bid, opening } from "./village-market.ts";
import { payroll, payrollContext } from "./village-payroll.ts";
import { routineContext } from "./village-routines.ts";
import { upbringing } from "./village-traits.ts";

export const budget = {
  formatVersion: 1,
  household: 0,
  account: 0,
  currency: 0,
  food: 4,
  from: 0,
  at: hour.from,
  authorizations: [
    { resident: 0, limit: 100 },
    { resident: 1, limit: 100 },
  ],
  housing: null,
  payments: [],
  offers: [],
};
export const shelter = { place: 0, vendor: 1, operationId: 50 };
export function portion(resident: number, importance = 12, units = 1) {
  return { resident, units, importance, halfSat: 1 };
}
export function meal(eventId: number, price: number, resident = 2, importance = 12) {
  return {
    kind: "MEAL",
    eventId,
    operationId: eventId + 100,
    vendor: 1,
    proposer: 0,
    price,
    portions: [portion(resident, importance)],
  };
}
export function household(cash = 20, food = 8) {
  const { foundation, visits } = routineContext();
  const opening = ledgerOpening();
  const resources = [
    ...opening.resources,
    ...[3, 4].map((id) => ({ resource: resourceId(id), kind: "GOODS" as const })),
  ];
  const account = accountId(1);
  const initial =
    cash === 0 ? [] : [{ account: accountId(0), resource: resourceId(0), amount: cash }];
  const inventory = food === 0 ? [] : [{ account, resource: resourceId(4), amount: food }];
  const balances = [
    ...initial,
    { account, resource: resourceId(0), amount: 130 },
    { account, resource: resourceId(3), amount: 2 },
    ...inventory,
  ];
  const ledger = value(createVillageLedger(foundation, { ...opening, resources, balances }));
  return { foundation, visits, ledger };
}
export function personalSupplier() {
  const { foundation } = routineContext();
  const base = ledgerOpening();
  const account = accountId(3);
  const holder = { kind: "RESIDENT" as const, resident: residentId(1) };
  const accounts = [...base.accounts, { account, holder }];
  const resource = resourceId(4);
  const resources = [...base.resources, { resource, kind: "GOODS" as const }];
  const balances = [
    { account: accountId(0), resource: resourceId(0), amount: 4 },
    { account, resource, amount: 1 },
  ];
  const ledger = value(createVillageLedger(foundation, { ...base, accounts, resources, balances }));
  return { foundation, ledger };
}
export function rental(amount = 6) {
  const ctx = household();
  const housing = value(
    createVillageHousing(ctx.foundation, {
      formatVersion: 1,
      costs: [{ place: placeId(0), amount }],
    }),
  );
  return { ...ctx, housing };
}
export function employed(cash: number) {
  const ctx = payrollContext(cash);
  const result = value(runVillagePayroll(ctx, payroll));
  const housing = value(
    createVillageHousing(ctx.foundation, {
      formatVersion: 1,
      costs: [{ place: placeId(2), amount: 3 }],
    }),
  );
  return { foundation: ctx.foundation, housing, ledger: result.ledger, wages: result.wages };
}
export function grainPurchase() {
  const ctx = afterHarvest();
  const seller = { ...ask(2, 6, 31001), lot: 10, until: 33000 };
  const buyer = { ...bid(0, 12, 31002), until: 33000 };
  const market = value(
    runVillageMarket(ctx, {
      ...opening,
      lotKg: 10,
      place: 3,
      opensAt: 31000,
      at: 32000,
      orders: [seller, buyer],
    }),
  );
  return { foundation: ctx.foundation, market, ledger: market.ledger };
}
export function outing(ledger: VillageLedger, resident = 0) {
  const ctx = routineContext();
  const { context, document } = upbringing([], 2000, resident);
  const formation = value(formVillageTraits(context, document));
  const log = { formatVersion: 1, resident, experiences: [] };
  const values = value(
    villageValuesAt({ formation, archive: emptyVillageArchive() }, log, instant(2000)),
  );
  const offer = {
    ...hobby,
    eventId: 20 + resident,
    payment: { ...ticket, operationId: ticket.operationId + resident },
  };
  return value(
    chooseVillageLeisure({ ...ctx, ledger, values }, { ...hour, resident, offers: [offer] }),
  );
}
