/** Accounting sources shared by the household budget checks. */
import { readFileSync } from "node:fs";
import { z } from "zod";
import {
  chooseVillageLeisure,
  createVillageHousing,
  createVillageLedger,
  economyAt,
  parseVillageLedgerFoundation,
  runLedgerOrders,
  runVillageMarket,
  type ResourceId,
  type VillageBudgetContext,
  type VillageBudgetRequest,
} from "@ai-fantasy/engine";
import { accountOf, factOf, instantOf, must, operationOf } from "./village-encounter-fixtures.ts";
import { loadOpening } from "./village-housing-support.ts";
import { hour, openLeisureScenario } from "./village-leisure-opening.ts";
import { marketDay } from "./village-market-cases.ts";
import { runDismissalPayroll } from "./village-payroll.ts";

const pos = z.uint32().positive();
const item = z.strictObject({ eventId: pos, price: pos, resident: z.uint32(), importance: pos });
const fixture = z.strictObject({
  formatVersion: z.literal(1),
  cash: pos,
  inventory: pos,
  loan: pos,
  installment: pos,
  offers: z.array(item).length(3),
});
const file = new URL("../../eval/village/economy/budget.json", import.meta.url);
const sample = fixture.parse(JSON.parse(readFileSync(file, "utf8")));
export const plan: VillageBudgetRequest = {
  formatVersion: 1,
  account: 0,
  household: 0,
  currency: 0,
  food: 4,
  from: 0,
  at: hour.from,
  housing: null,
  payments: [],
  offers: [],
  authorizations: [
    { resident: 0, limit: 10 },
    { resident: 1, limit: 10 },
  ],
};
export function meal(
  eventId: number,
  price: number,
  resident: number,
  importance: number,
  proposer = 0,
) {
  return {
    kind: "MEAL" as const,
    eventId,
    price,
    operationId: eventId + 100,
    vendor: 1,
    proposer,
    portions: [{ resident, units: 1, importance, halfSat: 1 }],
  };
}

export interface Check {
  ctx: VillageBudgetContext;
  request: VillageBudgetRequest;
}
type Opening = ReturnType<typeof openLeisureScenario>["ctx"];

function home(base: Opening, cash: number) {
  const funds = cash > 0 ? [{ account: 0, resource: 0, amount: cash }] : [];
  const opening = must(
    parseVillageLedgerFoundation({
      formatVersion: 1,
      accounts: base.ledger.accounts,
      resources: [...base.ledger.resources, { resource: 4, kind: "GOODS" }],
      balances: [
        ...funds,
        { account: 1, resource: 0, amount: 130 },
        { account: 1, resource: 4, amount: sample.inventory },
      ],
    }),
  );
  const ledger = must(createVillageLedger(base.foundation, opening));
  return { ...base, ledger };
}

function credit(base: Opening): Check {
  const ctx = home(base, 0);
  const loan = {
    kind: "LOAN" as const,
    creditor: accountOf(1),
    debtor: accountOf(0),
    resource: 0 as ResourceId,
    amount: sample.loan,
    fact: factOf(70),
    operationId: operationOf(1),
    dueDate: { year: 1, month: 1, day: 16 },
  };
  const { ledger } = must(runLedgerOrders(ctx.ledger, { instant: instantOf(20), orders: [loan] }));
  const [debt] = ledger.obligations;
  if (!debt) throw new Error("Missing household loan");
  const payments = [{ operationId: 2, obligation: debt.id, amount: sample.installment }];
  return { ctx: { ...ctx, ledger }, request: { ...plan, payments } };
}

function leisure(base: Opening): Check {
  const ctx = home(base, 3);
  const offers = [
    {
      eventId: 20,
      place: 4,
      pursuit: { kind: "HOBBY", topic: 5, variation: 1 },
      payment: { operationId: 11, counterparty: 1, amount: 3 },
    },
  ];
  const trial = must(chooseVillageLeisure(ctx, { ...hour, offers }));
  return { ctx: { ...ctx, leisure: [trial] }, request: { ...plan, offers: [meal(10, 3, 2, 12)] } };
}

function wage({ foundation }: Opening): Check {
  const { ledger, wages, payday } = runDismissalPayroll();
  return { ctx: { foundation, ledger, wages }, request: { ...plan, at: payday } };
}

function tradingLedger(base: Opening) {
  const opening = must(
    parseVillageLedgerFoundation({
      formatVersion: 1,
      accounts: base.ledger.accounts,
      resources: base.ledger.resources,
      balances: [
        { account: 0, resource: 0, amount: 20 },
        { account: 1, resource: 1, amount: 1 },
      ],
    }),
  );
  return must(createVillageLedger(base.foundation, opening));
}

function tradingStock(base: Opening) {
  const { foundation } = base;
  const housing = must(createVillageHousing(foundation, loadOpening()));
  const ledger = tradingLedger(base);
  const lot = {
    id: 7,
    amount: 1,
    resource: 1,
    account: 1,
    place: 4,
    author: 4,
    quality: 10000,
    condition: 10000,
    until: null,
  };
  return must(
    economyAt(
      { foundation, housing, ledger },
      {
        formatVersion: 1,
        catalog: [{ resource: 1, unit: "KILOGRAM" }],
        lots: [lot],
        tools: [],
        buildings: [],
        events: [],
      },
      instantOf(0),
    ),
  );
}

function trade(base: Opening): Check {
  const { foundation } = base;
  const stock = tradingStock(base);
  const terms = { submittedAt: 30000, until: 36001, expected: 7 };
  const orders = [
    { ...terms, id: 40, account: 0, agent: 0, side: "BUY", limit: 12 },
    { ...terms, id: 41, account: 1, agent: 4, side: "SELL", limit: 6, lot: 7 },
  ];
  const market = must(runVillageMarket({ foundation, stock }, { ...marketDay, orders }));
  return { ctx: { foundation, ledger: market.ledger, market }, request: plan };
}

/** Rebuild all eight alternatives with actual personal, payroll and market evidence. */
export function budgetCases() {
  const base = openLeisureScenario().ctx;
  const ctx = home(base, sample.cash);
  const pair = [meal(10, 4, 0, 12), meal(11, 4, 1, 16, 1)];
  const authorizations = [
    { resident: 0, limit: 4 },
    { resident: 1, limit: 0 },
  ];
  const offers = sample.offers.map((row) =>
    meal(row.eventId, row.price, row.resident, row.importance),
  );
  return {
    marginal: { ctx, request: { ...plan, offers: [meal(10, 2, 2, 12), meal(11, 2, 2, 12)] } },
    basket: { ctx, request: { ...plan, offers } },
    shared: { ctx, request: { ...plan, offers: pair } },
    restricted: { ctx, request: { ...plan, offers: pair, authorizations } },
    dependent: leisure(base),
    partial: credit(base),
    wage: wage(base),
    trade: trade(base),
  };
}
