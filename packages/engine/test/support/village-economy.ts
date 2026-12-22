/** Two families, ten sacks, two repair parts and one inherited tool (ECO-01). */
import { transferHousingTitle } from "../../src/village/housing.ts";
import { createVillageLedger, runLedgerOrders } from "../../src/village/ledger.ts";
import { instant, value } from "./village.ts";
import { baseFoundation } from "./village-foundation.ts";
import { baseHousing, grantOk, titleTransfer } from "./village-housing.ts";
import { accountId, ledgerOpening, reserveOrder, resourceId } from "./village-ledgers.ts";

/** Reuse the housing sale of LAR-05 and the accounts of LAR-04. */
export function economyContext(reserved = 0) {
  const foundation = baseFoundation();
  const grant = grantOk(foundation, baseHousing(), { fact: 100, holder: 3, until: 50 });
  const sale = titleTransfer({ fact: 101, at: 15 });
  const housing = value(transferHousingTitle(foundation, grant.housing, sale)).housing;
  const opening = ledgerOpening();
  const ledger = value(
    createVillageLedger(foundation, {
      ...opening,
      resources: [...opening.resources, { resource: resourceId(2), kind: "GOODS" }],
      balances: [
        ...opening.balances,
        { account: accountId(0), resource: resourceId(2), amount: 2 },
      ].sort((a, b) => a.account - b.account || a.resource - b.resource),
    }),
  );
  const orders = reserved === 0 ? [] : [reserveOrder(90, 0, 1, reserved)];
  return {
    foundation,
    housing,
    ledger: value(runLedgerOrders(ledger, { instant: instant(0), orders })).ledger,
  };
}

const details = { author: 4, quality: 9000, condition: 4000, place: 0 };
export const grain = { ...details, id: 10, account: 0, resource: 1, amount: 10, until: 100 };
export const parts = { ...grain, id: 11, resource: 2, amount: 2, until: null };
export const split = { kind: "SPLIT", fact: 200, at: 1, lot: 10, child: 12, amount: 3 };
export const merge = { kind: "MERGE", fact: 201, at: 2, source: 12, target: 10 };
export const loss = { kind: "LOSS", fact: 202, at: 3, lot: 12, amount: 1, operationId: 10 };
export const ship = {
  kind: "AUTHORIZE_LOT",
  fact: 203,
  at: 4,
  lot: 12,
  from: 0,
  to: 1,
  operationId: 11,
};
export const deliver = { kind: "SETTLE", fact: 204, at: 5, authorization: 203 };
export const lend = { kind: "GRANT_USE", fact: 205, at: 5, tool: 50, by: 0, to: 3, until: 10 };
export const bequest = {
  kind: "AUTHORIZE_SHARE",
  fact: 206,
  at: 6,
  tool: 50,
  from: 4,
  to: 1,
  amount: 6000,
  cause: "INHERITANCE",
};
export const inherit = { kind: "SETTLE", fact: 207, at: 7, authorization: 206 };
export const repair = {
  kind: "REPAIR",
  fact: 208,
  at: 16,
  tool: 50,
  by: 0,
  started: 12,
  lot: 11,
  condition: 8000,
  operationId: 12,
};

/** Untyped input deliberately crosses the public schema in every test. */
export function economyBook(events: readonly unknown[] = []) {
  return {
    formatVersion: 1,
    catalog: [
      { resource: 1, unit: "SACK" },
      { resource: 2, unit: "PIECE" },
    ],
    lots: [grain, parts],
    tools: [{ ...details, id: 50, holder: 4, custodian: 0 }],
    buildings: [details],
    events,
  };
}
