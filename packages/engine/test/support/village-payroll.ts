/** One confirmed mill shift funded by a dedicated operator account. */
import { createVillageLedger } from "../../src/village/ledger.ts";
import { value } from "./village.ts";
import { baseHousing } from "./village-housing.ts";
import { accountId, reserveOrder, resourceId, runLedgerOk } from "./village-ledgers.ts";
import { OPEN, needsContext } from "./village-needs.ts";
import { mill, plan, stock, workshop } from "./village-production.ts";
import { registry } from "./village-health.ts";

export function payrollContext(cash = 130, reserved = 0) {
  const { foundation, visits, life } = needsContext();
  const { accounts, resources } = workshop().ledger;
  const account = accountId(2);
  const funds = cash === 0 ? [] : [{ account, resource: resourceId(0), amount: cash }];
  const ledger = value(
    createVillageLedger(foundation, {
      formatVersion: 1,
      accounts,
      resources: [...resources, { resource: resourceId(5), kind: "GOODS" }],
      balances: [
        { account: accountId(0), resource: resourceId(0), amount: 5 },
        ...funds,
        { account, resource: resourceId(1), amount: 20 },
      ],
    }),
  );
  const orders = reserved === 0 ? [] : [reserveOrder(1, 2, 0, reserved)];
  return {
    foundation,
    visits,
    life,
    housing: baseHousing(),
    ledger: runLedgerOk(ledger, 0, orders).ledger,
  };
}

export const unit = { id: 7, account: 2, place: 3 };
export const offer = { fact: 200, at: 28_800, unit: 7, worker: 0, kind: "PAID", perMinute: 2 };
export const family = { ...offer, kind: "FAMILY", perMinute: 0 };
export const reply = { fact: 201, at: 28_801, offer: 200, accepted: true };
export const dismissal = { fact: 202, at: 32_400, contract: 201, kind: "DISMISSAL" };
export const assignment = { contract: 201, work: 101, from: 30_600, until: 34_200, present: true };
export const second = { ...assignment, work: 102, from: 34_200, until: 36_000 };
export const illness = { fact: 203, resident: 0, cause: "ILLNESS", from: 32_400, until: 34_200 };
export const member = { ...OPEN, food: 4, water: 5 };
export const shop = {
  formatVersion: 1,
  drawKey: plan.drawKey,
  resources: plan.resources,
  source: plan.source,
  inventory: { ...stock, catalog: [...stock.catalog, { resource: 5, unit: "LITRE" }] },
  orders: [mill],
};
export const payroll = {
  formatVersion: 1,
  units: [unit],
  offers: [offer],
  replies: [reply],
  exits: [],
  shifts: [assignment],
  workers: [member],
  health: registry(),
  workshop: shop,
};
