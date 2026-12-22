/** Small synthetic grain market and an actual harvest from ECO-02. */
import { economyAt } from "../../src/village/economy.ts";
import { createVillageLedger } from "../../src/village/ledger.ts";
import { compareLedgerBalances } from "../../src/village/ledger-shared.ts";
import { runVillageProduction } from "../../src/village/production.ts";
import { instant, value } from "./village.ts";
import { baseFoundation, foundationWithPlace, residentId } from "./village-foundation.ts";
import { baseHousing } from "./village-housing.ts";
import {
  accountId,
  householdHolder,
  ledgerOpening,
  reserveOrder,
  resourceId,
  runLedgerOk,
} from "./village-ledgers.ts";
import { harvest, plan, shift, worker, workshop } from "./village-production.ts";

export const opening = {
  formatVersion: 1,
  round: 1,
  pricing: "AUCTION",
  advertised: 10,
  currency: 0,
  grain: 1,
  place: 4,
  lotKg: 1,
  opensAt: 100,
  at: 200,
  drawKey: { low: 101, high: 202 },
};

export function bid(id: number, limit: number, submittedAt = 110 + id) {
  return { id, agent: id, account: id, side: "BUY", expected: 7, limit, submittedAt, until: 201 };
}

export function ask(id: number, limit: number, submittedAt = 110 + id) {
  return { ...bid(id, limit, submittedAt), side: "SELL", lot: id };
}

export const crossed = [ask(0, 6), ask(1, 9), ask(2, 12), bid(3, 13), bid(4, 10), bid(5, 5)];

function traders() {
  const personal = [0, 1, 2, 3, 4, 5, 3].map((agent, i) => ({
    account: accountId(i),
    holder: { kind: "RESIDENT", resident: residentId(agent) } as const,
  }));
  const joint = [7, 8].map((id) => ({ account: accountId(id), holder: householdHolder(0) }));
  return [...personal, ...joint];
}

interface Controls {
  readonly reserved?: boolean;
  readonly cash?: number;
  readonly until?: number;
  readonly place?: number;
  readonly quality?: number;
}

const goods = [0, 1, 2, 7];

function balancesOf(options: Controls) {
  const grain = goods.map((id) => ({ account: accountId(id), resource: resourceId(1), amount: 1 }));
  const cash = [3, 4, 5, 6, 8].map((id) => ({
    account: accountId(id),
    resource: resourceId(0),
    amount: options.cash ?? 20,
  }));
  return [...grain, ...cash].sort(compareLedgerBalances);
}

export function marketCase(options: Controls = {}) {
  const foundation = baseFoundation();
  const initial = value(
    createVillageLedger(foundation, {
      ...ledgerOpening(),
      accounts: traders(),
      balances: balancesOf(options),
    }),
  );
  const held = options.reserved ? [reserveOrder(1, 0, 1, 1), reserveOrder(2, 3, 0, 12)] : [];
  const ledger = runLedgerOk(initial, 0, held).ledger;
  const lots = goods.map((id) => ({
    id,
    account: id,
    resource: 1,
    place: options.place ?? 4,
    author: id,
    amount: 1,
    until: options.until ?? null,
    quality: options.quality ?? 10000,
    condition: 10000,
  }));
  const inventory = {
    formatVersion: 1,
    catalog: [{ resource: 1, unit: "KILOGRAM" }],
    lots,
    tools: [],
    events: [],
    buildings: [],
  };
  const stock = value(
    economyAt({ foundation, ledger, housing: baseHousing() }, inventory, instant(0)),
  );
  return { foundation, stock };
}

/** A workshop that admits both the grower and the resident representing household zero. */
export function afterHarvest() {
  const base = workshop();
  const knownBy = [0, 2, 4].map(residentId);
  const foundation = foundationWithPlace(base.foundation, 3, {
    allowed: knownBy,
    offers: [{ kind: "WORK", knownBy }],
  });
  const { accounts, resources, balances } = base.ledger;
  const ledger = value(
    createVillageLedger(foundation, {
      formatVersion: 1,
      accounts,
      resources,
      balances: [{ account: accountId(0), resource: resourceId(0), amount: 20 }, ...balances],
    }),
  );
  const stock = value(
    runVillageProduction(
      { ...base, foundation, ledger },
      {
        ...plan,
        routines: [worker(0, shift(100, 28800, 30600))],
        orders: [harvest],
      },
    ),
  );
  return { foundation, stock };
}
