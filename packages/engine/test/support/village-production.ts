/** Synthetic work orders, measured in kilograms and civil seconds. */
import { createVillageLedger } from "../../src/village/ledger.ts";
import { value } from "./village.ts";
import { baseFoundation, residentId } from "./village-foundation.ts";
import { baseHousing } from "./village-housing.ts";
import {
  accountId,
  ledgerOpening,
  reserveOrder,
  resourceId,
  runLedgerOk,
} from "./village-ledgers.ts";
import { routineDay, WORK } from "./village-routines.ts";

export function workshop(reserved = 0) {
  const foundation = baseFoundation();
  const base = ledgerOpening();
  const account = accountId(2);
  const holder = { kind: "RESIDENT", resident: residentId(2) } as const;
  const opening = value(
    createVillageLedger(foundation, {
      ...base,
      accounts: [...base.accounts, { account, holder }],
      resources: [
        ...base.resources,
        ...[2, 3, 4].map((id) => ({ resource: resourceId(id), kind: "GOODS" as const })),
      ],
      balances: [
        { account, resource: resourceId(0), amount: 130 },
        { account, resource: resourceId(1), amount: 20 },
      ],
    }),
  );
  const orders = reserved === 0 ? [] : [reserveOrder(1, 2, 1, reserved)];
  return { foundation, housing: baseHousing(), ledger: runLedgerOk(opening, 0, orders).ledger };
}

export function shift(eventId: number, from: number, until: number) {
  const payment = { operationId: eventId, counterparty: 2, amount: 1, at: 86_400 };
  return { ...WORK, eventId, from, until, payment };
}

export function worker(resident: number, ...offers: readonly unknown[]) {
  return { ...routineDay(...offers), resident, account: resident === 0 ? 0 : 1 };
}

const physical = { author: 0, place: 3, quality: 9000, condition: 2000 };
export const tool = { ...physical, id: 50, holder: 0, custodian: 0 };
export const grain = { ...physical, id: 8, resource: 1, account: 2, amount: 20, until: null };
export const stock = {
  formatVersion: 1,
  catalog: [1, 2, 3, 4].map((resource) => ({ resource, unit: "KILOGRAM" })),
  lots: [grain],
  tools: [tool, { ...tool, id: 51, holder: 4, custodian: 4 }],
  events: [],
  buildings: [],
};
export const source = {
  id: 90,
  place: 3,
  account: 2,
  quantity: 10,
  from: 0,
  until: 86_400,
  yield: 10,
};
export const harvest = { recipe: "HARVEST", work: 100, requested: 20, output: 10 };
export const mill = { recipe: "MILL", work: 101, lot: 8, tool: 50, requested: 20, output: 11 };
export const bake = { recipe: "BAKE", work: 102, lot: 11, tool: 50, requested: 8, output: 13 };
export const half = { ...mill, stop: { at: 32_400, loss: 0 } };
export const again = { ...mill, work: 102, output: 14, resume: 101 };
export const milling = shift(101, 30_600, 34_200);
export const extra = shift(102, 34_200, 36_000);
export const plan = {
  formatVersion: 1,
  resources: { grain: 1, flour: 2, bran: 3, food: 4 },
  inventory: stock,
  drawKey: { low: 4, high: 8 },
  source,
  routines: [worker(0, shift(100, 28_800, 30_600), milling, extra)],
  orders: [harvest, { ...mill, lot: 10 }, bake],
};
