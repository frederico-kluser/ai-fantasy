import { describe, expect, it } from "vitest";
import { value } from "../../test/support/village.ts";
import {
  budget,
  employed,
  grainPurchase,
  household,
  meal,
  outing,
  personalSupplier,
  portion,
  rental,
  shelter,
} from "../../test/support/village-budget.ts";
import {
  accountId,
  loanOrder,
  paymentOrder,
  reserveOrder,
  resourceId,
  runLedgerOk,
} from "../../test/support/village-ledgers.ts";
import { itemAt } from "../domain/lookup.ts";
import { hashState } from "../session/hash.ts";
import { runVillageBudget } from "./budget.ts";
import { balanceOf, ledgerReport } from "./ledger.ts";

describe("income, inventory and commitments of one household (ECO-05)", () => {
  it("given an occupied dwelling at a known cost when its bill is omitted then spending stops", () => {
    const result = runVillageBudget(rental(), { ...budget, offers: [meal(10, 20)] });
    expect(result).toMatchObject({ ok: false, error: { code: "INVALID_HOUSING" } });
  });

  it("given housing above the free balance when settling then the report keeps the unpaid difference", () => {
    const result = value(
      runVillageBudget(rental(25), { ...budget, housing: shelter, offers: [meal(10, 1)] }),
    );
    expect(result.housing).toMatchObject({ status: "SHORTFALL", paid: 20, remaining: 5 });
    expect(result.cash).toMatchObject({ available: 0, closing: 0 });
    expect(result.decisions).toEqual([]);
    expect(result.benefits).toMatchObject([
      { kind: "HOUSING", resident: 0, cost: 5 },
      { kind: "HOUSING", resident: 1, cost: 5 },
      { kind: "HOUSING", resident: 2, cost: 5 },
      { kind: "HOUSING", resident: 3, cost: 5 },
    ]);
  });

  it("given a payment already in this window when reopening then principal is counted without another withdrawal", () => {
    const ctx = household(0);
    const lent = runLedgerOk(ctx.ledger, 10, [loanOrder(1, 1, 0, 7)]).ledger;
    const ledger = runLedgerOk(lent, 20, [
      paymentOrder(2, itemAt(lent.obligations, 0).id, 3),
    ]).ledger;
    const result = value(runVillageBudget({ ...ctx, ledger }, budget));
    expect(result.cash).toMatchObject({
      principal: 3,
      priorPrincipal: 3,
      credit: 7,
      opening: 4,
      closing: 4,
      savings: 0,
    });
  });

  it("given a grain market with payroll still pending when the cut reaches its deadline then a budget cannot bypass settlement", () => {
    expect(runVillageBudget(grainPurchase(), { ...budget, at: 86400 }).ok).toBe(false);
  });

  it("given a ticket from another balance revision when authorizing it then the stale draft is refused", () => {
    const ctx = household(10);
    const leisure = [outing(ctx.ledger)];
    const ledger = runLedgerOk(ctx.ledger, 10, [reserveOrder(2, 0, 0, 1)]).ledger;
    expect(runVillageBudget({ ...ctx, ledger, leisure }, budget).ok).toBe(false);
  });

  it("given a prior cash reservation when housing and tickets compete then only the unreserved balance after shelter is offered", () => {
    const ctx = rental();
    const ledger = runLedgerOk(ctx.ledger, 10, [reserveOrder(1, 0, 0, 7)]).ledger;
    const request = { ...budget, housing: shelter, offers: [meal(22, 8)] };
    const result = value(runVillageBudget({ ...ctx, ledger }, request));
    expect(result.cash).toMatchObject({
      opening: 20,
      reserved: 7,
      available: 7,
      consumption: 6,
      closing: 14,
      savings: -6,
    });
    expect(result.housing).toMatchObject({ status: "PAID", projected: 6, paid: 6, remaining: 0 });
    expect(result.ledger.reservations).toEqual(ledger.reservations);
    expect(result.decisions).toEqual([]);
    expect(result.refused).toContainEqual({ eventId: 22, reason: "NO_CASH" });
  });

  it("given wages actually received when the workshop can only partly pay then later income never creates a dwelling", () => {
    const request = { ...budget, at: 86400, housing: { ...shelter, place: 2, operationId: 500 } };
    const low = value(runVillageBudget(employed(11), request));
    const high = value(runVillageBudget(employed(130), request));
    expect(low.cash).toMatchObject({
      earned: 120,
      income: 10,
      arrears: 110,
      opening: 15,
      closing: 15,
      savings: 10,
    });
    expect(high.cash).toMatchObject({ income: 120, arrears: 0, opening: 125, closing: 125 });
    expect(low.housing.status).toBe("UNAVAILABLE");
    expect(high.housing.status).toBe("UNAVAILABLE");
    expect(high.benefits).toEqual([]);
  });

  it("given a duplicated or altered wage receipt when reconciling then no extra income can be reported", () => {
    const ctx = employed(11);
    const wage = itemAt(ctx.wages, 0);
    const request = { ...budget, at: 86400 };
    expect(runVillageBudget({ ...ctx, wages: [wage, wage] }, request).ok).toBe(false);
    expect(
      runVillageBudget({ ...ctx, wages: [{ ...wage, paid: 11, arrears: 109 }] }, request).ok,
    ).toBe(false);
  });

  it("given disbursed credit already in the book when paying part of the principal then debt and cash fall without consumption", () => {
    const ctx = household(0);
    const ledger = runLedgerOk(ctx.ledger, 10, [loanOrder(1, 1, 0, 7)]).ledger;
    const obligation = itemAt(ledger.obligations, 0).id;
    const payments = [{ operationId: 2, obligation, amount: 3 }];
    const result = value(runVillageBudget({ ...ctx, ledger }, { ...budget, payments }));
    expect(result.cash).toMatchObject({
      opening: 7,
      credit: 7,
      income: 0,
      principal: 3,
      consumption: 0,
      closing: 4,
      savings: 0,
    });
    expect(result.ledger.obligations[0]?.outstanding).toBe(4);
    expect(result.payments).toMatchObject([{ obligation, paid: 3, remaining: 4 }]);
    expect(ledgerReport(result.ledger).closes).toBe(true);
  });

  it("given an outstanding loan when cash is reserved then the collection applies only the free amount", () => {
    const ctx = household(0);
    const lent = runLedgerOk(ctx.ledger, 10, [loanOrder(1, 1, 0, 7)]).ledger;
    const ledger = runLedgerOk(lent, 20, [reserveOrder(2, 0, 0, 5)]).ledger;
    const payments = [{ operationId: 3, obligation: itemAt(ledger.obligations, 0).id, amount: 7 }];
    const result = value(runVillageBudget({ ...ctx, ledger }, { ...budget, payments }));
    expect(result.payments).toMatchObject([{ paid: 2, remaining: 5 }]);
    expect(result.cash).toMatchObject({ principal: 2, available: 0, closing: 5, savings: 0 });
  });

  it("given a settled local market when reopening its grain purchase then the two receipts prove inventory instead of a second debit", () => {
    const ctx = grainPurchase();
    const result = value(runVillageBudget(ctx, budget));
    expect(result.cash).toMatchObject({
      stockPurchases: 9,
      opening: 11,
      closing: 11,
      savings: 0,
      consumption: 0,
    });
    expect(result.ledger.entries).toEqual(ctx.ledger.entries);
    expect(balanceOf(result.ledger, accountId(0), resourceId(1))).toBe(10);
    const trade = itemAt(ctx.market.trades, 0);
    const market = { ...ctx.market, trades: [{ ...trade, price: 8 }] };
    expect(runVillageBudget({ ...ctx, market }, budget).ok).toBe(false);
  });
});

describe("authorizing and sharing purchases", () => {
  it("given personal stock of a household member when the common account pays then the internal transfer yields no household income", () => {
    const ctx = personalSupplier();
    const request = { ...budget, offers: [{ ...meal(10, 3), vendor: 3 }] };
    const result = value(runVillageBudget(ctx, request));
    expect(result.benefits).toMatchObject([{ resident: 2, units: 1, cost: 3 }]);
    expect(result.cash).toMatchObject({ income: 0, savings: -3, closing: 1 });
    const { ledger } = result;
    expect(balanceOf(ledger, accountId(3), resourceId(4))).toBe(0);
    expect(balanceOf(ledger, accountId(3), resourceId(0))).toBe(3);
    const next = { ...budget, from: budget.at + 1, at: budget.at + 1 };
    const reopened = value(runVillageBudget({ ...ctx, ledger }, next));
    expect(reopened.cash).toMatchObject({ income: 0, stockSales: 0, opening: 1, closing: 1 });
  });

  it("given a caretaker with one ticket or food for a dependent when money runs out then the child receives the meal and the ticket is the alternative", () => {
    const ctx = household(3);
    const leisure = [outing(ctx.ledger)];
    const result = value(
      runVillageBudget({ ...ctx, leisure }, { ...budget, offers: [meal(10, 3)] }),
    );
    expect(result.decisions).toMatchObject([
      { eventId: 10, proposer: 0, price: 3, alternative: { events: [20], cost: 3 } },
    ]);
    expect(result.benefits).toMatchObject([
      { eventId: 10, resident: 2, units: 1, cost: 3, points: 6 },
    ]);
    expect(result.cash).toMatchObject({ consumption: 3, closing: 0 });
    expect(result.visits).toEqual(ctx.visits);
    expect(result.ledger.receipts).toHaveLength(3);
  });

  it("given two planned outings with authority over the same three coins when settling then just one person takes the hour", () => {
    const ctx = household(3);
    const leisure = [outing(ctx.ledger, 1), outing(ctx.ledger)];
    const result = value(runVillageBudget({ ...ctx, leisure }, budget));
    expect(result.decisions).toMatchObject([{ eventId: 20, alternative: { events: [21] } }]);
    expect(result.benefits).toMatchObject([{ resident: 0, cost: 3, points: 3000 }]);
    expect(result.visits?.stays).toMatchObject([{ resident: 0, eventId: 20 }]);
    expect(result.ledger.receipts).toHaveLength(1);
    expect(result.cash.closing).toBe(0);
  });

  it("given one shared meal when splitting three servings then the book moves, consumes and charges them once", () => {
    const ctx = household();
    const before = hashState(ctx);
    const portions = [portion(2, 12, 2), portion(0)];
    const offer = { ...meal(10, 5), portions };
    const result = value(runVillageBudget(ctx, { ...budget, offers: [offer] }));
    expect(result.benefits).toMatchObject([
      { resident: 0, units: 1, cost: 2, points: 6 },
      { resident: 2, units: 2, cost: 3, points: 8 },
    ]);
    expect(balanceOf(result.ledger, accountId(1), resourceId(4))).toBe(5);
    expect(balanceOf(result.ledger, accountId(0), resourceId(4))).toBe(0);
    expect(balanceOf(result.ledger, accountId(1), resourceId(0))).toBe(135);
    expect(result.ledger.entries.slice(-3)).toMatchObject([
      { kind: "TRANSFER", amount: 5 },
      { kind: "TRANSFER", amount: 3 },
      { kind: "LOSS", amount: 3 },
    ]);
    expect(result.cash).toMatchObject({ closing: 15, consumption: 5 });
    expect(ledgerReport(result.ledger).closes).toBe(true);
    expect(hashState(ctx)).toBe(before);
    expect(
      value(
        runVillageBudget(ctx, {
          ...budget,
          offers: [{ ...offer, portions: portions.toReversed() }],
        }),
      ),
    ).toEqual(result);
    expect(
      runVillageBudget({ ...ctx, ledger: result.ledger }, { ...budget, offers: [offer] }).ok,
    ).toBe(false);
  });

  it("given competing meals when most stock is reserved then the supplier cannot deliver the same serving twice", () => {
    const ctx = household(20, 4);
    const ledger = runLedgerOk(ctx.ledger, 10, [reserveOrder(2, 1, 4, 3)]).ledger;
    const large = { ...meal(12, 2), portions: [portion(2, 12, 2)] };
    const offers = [meal(11, 1), meal(10, 1), large];
    const result = value(runVillageBudget({ ...ctx, ledger }, { ...budget, offers }));
    expect(result.decisions).toMatchObject([{ eventId: 10 }]);
    expect(result.refused).toContainEqual({ eventId: 12, reason: "NO_STOCK" });
    expect(balanceOf(result.ledger, accountId(1), resourceId(4))).toBe(3);
    expect(result.ledger.reservations).toEqual(ledger.reservations);
  });

  it("given one shared durable when both users benefit then the household keeps one item and pays only once", () => {
    const ctx = household();
    const shared = {
      ...meal(10, 5),
      kind: "SHARED",
      resource: 3,
      quantity: 1,
      portions: [portion(0), portion(1)],
    };
    const result = value(runVillageBudget(ctx, { ...budget, offers: [shared] }));
    expect(balanceOf(result.ledger, accountId(0), resourceId(3))).toBe(1);
    expect(result.benefits).toMatchObject([
      { resident: 0, cost: 3 },
      { resident: 1, cost: 2 },
    ]);
    expect(result.ledger.receipts).toHaveLength(2);
    expect(result.cash.consumption).toBe(5);
  });

  it("given a diminishing benefit when buying the second serving then marginal points fall from six to two", () => {
    const result = value(
      runVillageBudget(household(), { ...budget, offers: [meal(10, 2), meal(11, 2)] }),
    );
    expect(result.benefits).toMatchObject([
      { eventId: 10, points: 6 },
      { eventId: 11, points: 2 },
    ]);
  });

  it("given the indivisible R10 basket when enumerating then two smaller offers beat a greedy first purchase", () => {
    const ctx = household(4);
    const offers = [meal(10, 3, 0, 10), meal(11, 2, 1, 6), meal(12, 2, 2, 6)];
    const result = value(runVillageBudget(ctx, { ...budget, offers }));
    expect(result.decisions).toMatchObject([{ eventId: 11 }, { eventId: 12 }]);
    expect(result.score).toBe(6);
    expect(result.cash.closing).toBe(0);
    expect(
      hashState(value(runVillageBudget(ctx, { ...budget, offers: offers.toReversed() }))),
    ).toBe(hashState(result));
  });

  it("given disagreements over the same cash when authority shifts then personal priorities and actual recipients remain distinct", () => {
    const ctx = household(4);
    const offers = [meal(10, 4, 0, 12), { ...meal(11, 4, 1, 16), proposer: 1 }];
    const shared = value(runVillageBudget(ctx, { ...budget, offers }));
    expect(shared.preferences).toMatchObject([
      { resident: 0, events: [10] },
      { resident: 1, events: [11] },
    ]);
    expect(shared.benefits).toMatchObject([{ resident: 1, cost: 4 }]);
    const authorizations = [
      { resident: 0, limit: 4 },
      { resident: 1, limit: 0 },
    ];
    const individual = value(runVillageBudget(ctx, { ...budget, offers, authorizations }));
    expect(individual.benefits).toMatchObject([{ resident: 0, cost: 4 }]);
    expect(individual.refused).toContainEqual({ eventId: 11, reason: "LIMIT" });
  });

  it.each([
    { formatVersion: 2 },
    { fees: 1 },
    { account: 1 },
    { offers: [meal(10, 4, 5)] },
    { offers: [meal(10, 3), meal(10, 4)] },
    { offers: [{ ...meal(10, 3), portions: [portion(0), portion(0)] }] },
    {
      authorizations: [
        { resident: 0, limit: 3 },
        { resident: 0, limit: 3 },
      ],
    },
    { offers: [meal(10, 4, 0, 10), meal(11, 4, 0, 12)] },
  ])("given invalid budget %# when opening then no ledger change escapes", (fields) => {
    const ctx = household();
    const before = hashState(ctx);
    expect(runVillageBudget(ctx, { ...budget, ...fields }).ok).toBe(false);
    expect(hashState(ctx)).toBe(before);
  });
});
