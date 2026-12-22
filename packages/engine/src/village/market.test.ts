import { describe, expect, it } from "vitest";

import { value } from "../../test/support/village.ts";
import { foundationWithPlace, residentId } from "../../test/support/village-foundation.ts";
import { accountId, resourceId } from "../../test/support/village-ledgers.ts";
import {
  afterHarvest,
  ask,
  bid,
  crossed,
  marketCase,
  opening,
} from "../../test/support/village-market.ts";
import { hashState } from "../session/hash.ts";
import { balanceOf, checkVillageLedger, freeBalanceOf, ledgerReport } from "./ledger.ts";
import { readVillageMarketQuote, runVillageMarket } from "./market.ts";

describe("settled local grain sales (ECO-04)", () => {
  it("given three asks and bids when closing then each authorized sale moves one lot and one payment", () => {
    const context = marketCase();
    const before = hashState(context);
    const result = value(runVillageMarket(context, { ...opening, orders: crossed }));
    expect(result).toMatchObject({
      advertised: 10,
      realized: 9,
      authorizations: [
        { buyer: 3, seller: 0, price: 9 },
        { buyer: 4, seller: 1, price: 9 },
      ],
      trades: [
        { lot: 0, price: 9 },
        { lot: 1, price: 9 },
      ],
      refused: [
        { order: 2, reason: "UNMATCHED" },
        { order: 5, reason: "UNMATCHED" },
      ],
    });
    expect(result.reservations).toHaveLength(6);
    expect(result.reservations[3]).toMatchObject({ order: 3, quantity: 13, releasedAt: 200 });
    expect(result.ledger.receipts).toHaveLength(16);
    expect(result.ledger.entries).toHaveLength(context.stock.ledger.entries.length + 4);
    expect(result.ledger.reservations).toEqual([]);
    expect(balanceOf(result.ledger, accountId(0), resourceId(0))).toBe(9);
    expect(freeBalanceOf(result.ledger, accountId(3), resourceId(0))).toBe(11);
    expect(balanceOf(result.ledger, accountId(3), resourceId(1))).toBe(1);
    expect(result.lots[0]).toMatchObject({
      account: 3,
      holder: { kind: "RESIDENT", resident: 3 },
      author: 0,
      origins: [{ root: 0, amount: 1 }],
    });
    expect(checkVillageLedger(result.ledger).ok).toBe(true);
    expect(ledgerReport(result.ledger).closes).toBe(true);
    expect(hashState(context)).toBe(before);
  });

  it("given the last lot when three bids tie then the oldest bid wins and simultaneous bids use the same recorded draw", () => {
    const ctx = marketCase();
    const oldest = [ask(0, 6), bid(3, 10, 119), bid(4, 10, 116), bid(5, 10, 115)];
    const early = value(runVillageMarket(ctx, { ...opening, orders: oldest }));
    expect(early.authorizations).toMatchObject([{ buyer: 5, seller: 0, price: 8 }]);
    const orders = [ask(0, 6), bid(3, 10, 120), bid(4, 10, 120), bid(5, 10, 120)];
    const sorted = value(runVillageMarket(ctx, { ...opening, orders }));
    const indexed = value(
      runVillageMarket(ctx, { ...opening, orders: orders.toReversed() }, "INDEX"),
    );
    expect(sorted.draws).toHaveLength(2);
    expect(sorted.trades).toHaveLength(1);
    expect(sorted).toStrictEqual(indexed);
  });

  it.each([
    { orders: [] },
    { orders: [bid(3, 13), bid(4, 10)] },
    { orders: [ask(0, 11), bid(3, 10)] },
  ])(
    "given book %# without crossing when closing then no advertised value becomes an observed price",
    ({ orders }) => {
      const ctx = marketCase();
      const market = value(runVillageMarket(ctx, { ...opening, orders }));
      expect(market).toMatchObject({ realized: null, authorizations: [], trades: [] });
      expect(market.ledger.entries).toEqual(ctx.stock.ledger.entries);
      expect(market.ledger.reservations).toEqual([]);
      expect(market.ledger.instant).toBe(opening.at);
    },
  );

  it("given funds and stock already reserved when offering them then the prior claims stay intact", () => {
    const ctx = marketCase({ reserved: true });
    const orders = [ask(0, 6), bid(3, 10)];
    const result = value(runVillageMarket(ctx, { ...opening, orders }));
    expect(result.refused).toMatchObject([
      { order: 0, reason: "NO_GRAIN" },
      { order: 3, reason: "NO_FUNDS" },
    ]);
    expect(result.ledger.reservations).toEqual(ctx.stock.ledger.reservations);
    expect(result.ledger.entries).toEqual(ctx.stock.ledger.entries);
  });

  it("given a bid beyond cash when authorizing then the buyer cannot borrow the difference", () => {
    const ctx = marketCase({ cash: 9 });
    const orders = [ask(0, 6), bid(3, 10)];
    const result = value(runVillageMarket(ctx, { ...opening, orders }));
    expect(result.realized).toBeNull();
    expect(result.refused).toContainEqual({ order: 3, reason: "NO_FUNDS" });
    expect(result.ledger.obligations).toEqual([]);
  });

  it("given expiry before and exactly at close when settling then releases are dated and the next round has no stale price", () => {
    const ctx = marketCase();
    const orders = [
      { ...ask(0, 6), until: 111 },
      { ...bid(3, 13), until: 200 },
    ];
    const result = value(runVillageMarket(ctx, { ...opening, orders }));
    expect(result.reservations).toMatchObject([{ releasedAt: 111 }, { releasedAt: 200 }]);
    expect(result.refused).toEqual([
      { order: 0, reason: "EXPIRED" },
      { order: 3, reason: "EXPIRED" },
    ]);
    expect(result.realized).toBeNull();
    expect(result.ledger.reservations).toEqual([]);
  });

  it("given a settled opening when replaying an old round then its transfers cannot be repeated", () => {
    const context = marketCase();
    const request = { ...opening, orders: crossed };
    const market = value(runVillageMarket(context, request));
    const next = { ...context, stock: market };
    expect(runVillageMarket(next, request)).toEqual({ ok: false, error: { code: "PAST_MARKET" } });
    expect(
      value(runVillageMarket(next, { ...opening, round: 2, opensAt: 200, at: 400, orders: [] }))
        .realized,
    ).toBeNull();
    expect(hashState(value(runVillageMarket(context, request)))).toBe(hashState(market));
  });

  it("given household representatives using distinct accounts when the owner is both parties then neither side trades", () => {
    const orders = [
      { ...ask(7, 6), agent: 0 },
      { ...bid(8, 13), agent: 1 },
    ];
    const result = value(runVillageMarket(marketCase(), { ...opening, orders }));
    expect(result.refused).toEqual([
      { order: 7, reason: "DUPLICATE_PARTICIPANT" },
      { order: 8, reason: "DUPLICATE_PARTICIPANT" },
    ]);
    expect(result.reservations).toEqual([]);
    expect(result.realized).toBeNull();
  });

  it("given one person bidding from two accounts when admitting orders then neither can monopolize the book", () => {
    const orders = [bid(3, 10), { ...bid(6, 11), agent: 3 }, ask(0, 6)];
    const market = value(runVillageMarket(marketCase(), { ...opening, orders }));
    expect(market.trades).toEqual([]);
    expect(market.reservations).toMatchObject([{ order: 0 }]);
  });

  it.each([{ until: 200 }, { place: 0 }, { quality: 8000 }])(
    "given incompatible stock %# when offering then the lot stays put",
    (control) => {
      const ctx = marketCase(control);
      const result = value(runVillageMarket(ctx, { ...opening, orders: [ask(0, 6), bid(3, 13)] }));
      expect(result.refused).toContainEqual({ order: 0, reason: "INVALID_LOT" });
      expect(result.lots).toEqual(ctx.stock.lots);
    },
  );
});

describe("authorized local information and physical supply", () => {
  it("given a local announcement when a resident reads it then private bids and beliefs stay private", () => {
    const ctx = marketCase();
    const foundation = foundationWithPlace(ctx.foundation, 4, {
      offers: [{ kind: "MEET", knownBy: [0, 3].map(residentId) }],
    });
    const result = value(runVillageMarket({ ...ctx, foundation }, { ...opening, orders: crossed }));
    expect(result.refused).toContainEqual({ order: 1, reason: "NOT_LOCAL" });
    expect(readVillageMarketQuote(foundation, result, 1)).toBeNull();
    expect(readVillageMarketQuote(foundation, result, 3)).toEqual({
      at: 200,
      place: 4,
      grain: 1,
      lotKg: 1,
      currency: 0,
      advertised: 10,
      realized: 9,
      volume: 1,
    });
    expect(result.orders[0]).toMatchObject({ limit: 6, expected: 7 });
  });

  it("given a forged seller and a late bid when admitting then neither may suppress a real order", () => {
    const stolen = { ...ask(0, 6), id: 9, agent: 3 };
    const orders = [ask(0, 6), bid(3, 13), stolen, bid(4, 10, 200)];
    const result = value(runVillageMarket(marketCase(), { ...opening, orders }));
    expect(result.refused).toContainEqual({ order: 9, reason: "NO_AUTHORITY" });
    expect(result.refused).toContainEqual({ order: 4, reason: "OUTSIDE_WINDOW" });
    expect(result.trades).toHaveLength(1);
  });

  it("given a posted price and an odd marginal spread when pricing then only the selected policy determines settlement", () => {
    const ctx = marketCase();
    const book = { ...opening, orders: crossed };
    expect(value(runVillageMarket(ctx, { ...book, pricing: "POSTED" })).realized).toBe(10);
    expect(value(runVillageMarket(ctx, { ...book, pricing: "ALTERNATE" })).realized).toBe(9);
    expect(value(runVillageMarket(ctx, { ...book, pricing: "ALTERNATE", round: 2 })).realized).toBe(
      10,
    );
    const rigid = { ...book, pricing: "POSTED", advertised: 14 };
    expect(value(runVillageMarket(ctx, rigid)).realized).toBeNull();
  });

  it("given a real harvest when trading a ten kilogram lot then the buyer inherits the roots and payroll stays pending", () => {
    const ctx = afterHarvest();
    const seller = { ...ask(2, 6, 31001), lot: 10, until: 33000 };
    const buyer = { ...bid(0, 12, 31002), until: 33000 };
    const book = {
      ...opening,
      lotKg: 10,
      place: 3,
      opensAt: 31000,
      at: 32000,
      orders: [seller, buyer],
    };
    const market = value(runVillageMarket(ctx, book));
    expect(market.realized).toBe(9);
    expect(market.lots).toContainEqual({
      ...ctx.stock.lots[1],
      account: 0,
      holder: { kind: "HOUSEHOLD", household: 0 },
    });
    expect(market.pending).toEqual(ctx.stock.pending);
    expect(market.reservations[0]?.reserve).toBeGreaterThan(100);
    expect(balanceOf(market.ledger, accountId(0), resourceId(1))).toBe(10);
    expect(balanceOf(market.ledger, accountId(2), resourceId(1))).toBe(20);
    expect(runVillageMarket(ctx, { ...book, at: 86400 }).ok).toBe(false);
  });

  it.each([
    { formatVersion: 2 },
    { at: 100 },
    { advertised: 15 },
    { currency: 1 },
    { orders: [ask(0, 6), ask(0, 7)] },
    { orders: [{ ...bid(3, 4), quantity: 2 }] },
    { orders: [bid(3, -1)] },
    { orders: [{ ...bid(3, 10), until: 111 }] },
  ])("given malformed book %# when opening then no partial reservation escapes", (input) => {
    const ctx = marketCase();
    const before = hashState(ctx);
    expect(runVillageMarket(ctx, { ...opening, orders: [], ...input }).ok).toBe(false);
    expect(hashState(ctx)).toBe(before);
  });
});
