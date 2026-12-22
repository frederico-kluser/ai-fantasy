import { describe, expect, it } from "vitest";

import { instant, value } from "../../test/support/village.ts";
import {
  bequest,
  deliver,
  economyBook,
  economyContext,
  grain,
  inherit,
  lend,
  loss,
  merge,
  parts,
  repair,
  ship,
  split,
} from "../../test/support/village-economy.ts";
import { accountId, lossOrder, resourceId } from "../../test/support/village-ledgers.ts";
import { hashState } from "../session/hash.ts";
import { balanceOf, runLedgerOrders } from "./ledger.ts";
import { economyAt } from "./index.ts";

function read(events: readonly unknown[], at = 20) {
  return value(economyAt(economyContext(), economyBook(events), instant(at)));
}

function rejected(raw: unknown) {
  return economyAt(economyContext(), raw, instant(20));
}

describe("commodity roots (ECO-01)", () => {
  it("given ten sacks when splitting three then both lots trace to the same root and balance", () => {
    const state = read([split]);
    expect(state.lots).toMatchObject([
      { ...grain, amount: 7, unit: "SACK", origins: [{ root: 10, amount: 7 }] },
      parts,
      { ...grain, id: 12, amount: 3, unit: "SACK", origins: [{ root: 10, amount: 3 }] },
    ]);
    expect(balanceOf(state.ledger, accountId(0), resourceId(1))).toBe(10);
  });

  it("given merged roots when splitting and losing a sack then each root still reconciles", () => {
    const book = {
      ...economyBook([{ ...merge, source: 13, at: 0 }, split, loss]),
      lots: [{ ...grain, amount: 2 }, parts, { ...grain, id: 13, amount: 8 }],
    };
    const state = value(economyAt(economyContext(), book, instant(3)));
    expect(state.lots).toMatchObject([
      { id: 10, origins: [{ root: 13, amount: 7 }] },
      parts,
      {
        id: 12,
        origins: [
          { root: 10, amount: 1 },
          { root: 13, amount: 1 },
        ],
      },
    ]);
    expect(state.losses).toMatchObject([
      { cause: "LOSS", fact: 202, origins: [{ root: 10, amount: 1 }] },
    ]);
    expect(balanceOf(state.ledger, accountId(0), resourceId(1))).toBe(9);
  });

  it.each([{ quality: 10 }, { condition: 5000 }, { author: 6 }, { until: 40 }, { place: 1 }])(
    "given a different $0 when merging then the lots stay apart",
    (change) => {
      const book = {
        ...economyBook([merge]),
        lots: [{ ...grain, amount: 7 }, parts, { ...grain, id: 12, amount: 3, ...change }],
      };
      expect(rejected(book)).toMatchObject({
        ok: false,
        error: { code: "INCOMPATIBLE_LOTS", fact: 201 },
      });
    },
  );

  it("given sacks and pieces when merging then physical units stay distinct", () => {
    expect(rejected(economyBook([{ ...merge, source: 11 }]))).toMatchObject({
      ok: false,
      error: { code: "INCOMPATIBLE_LOTS" },
    });
  });

  it("given a retired child when splitting again then the id cannot be recycled", () => {
    expect(rejected(economyBook([split, merge, { ...split, at: 3, fact: 250 }]))).toMatchObject({
      ok: false,
      error: { code: "DUPLICATE_ASSET", fact: 250 },
    });
  });

  it("given ten sacks when splitting ten then no empty original can remain", () => {
    expect(rejected(economyBook([{ ...split, amount: 10 }]))).toMatchObject({
      ok: false,
      error: { code: "INVALID_AMOUNT" },
    });
  });

  it("given an extra sack in the opening when reconciling then the ledger prevents creation", () => {
    expect(rejected({ ...economyBook(), lots: [{ ...grain, amount: 11 }, parts] })).toMatchObject({
      ok: false,
      error: { code: "STOCK_MISMATCH" },
    });
  });
});

describe("delivery and loss (ECO-01)", () => {
  it("given an authorized shipment when delivered then only settlement moves two remaining sacks", () => {
    const events = [split, loss, ship, deliver];
    const before = read(events, 4);
    const after = read(events, 5);
    expect(before.lots[2]).toMatchObject({ id: 12, account: 0, amount: 2 });
    expect(after.lots[2]).toMatchObject({
      id: 12,
      account: 1,
      holder: { kind: "HOUSEHOLD", household: 1 },
      amount: 2,
    });
    expect(balanceOf(after.ledger, accountId(0), resourceId(1))).toBe(7);
    expect(balanceOf(after.ledger, accountId(1), resourceId(1))).toBe(2);
  });

  it("given eight reserved sacks when delivering three then neither stock nor book changes", () => {
    const ctx = economyContext(8);
    const before = hashState(ctx);
    expect(economyAt(ctx, economyBook([split, ship, deliver]), instant(5))).toMatchObject({
      ok: false,
      error: { code: "LEDGER_REFUSED", fact: 204 },
    });
    expect(hashState(ctx)).toBe(before);
  });

  it("given a changed lot when delivering an older authorization then it must be renewed", () => {
    const events = [split, ship, { ...loss, at: 4, fact: 290 }, deliver];
    expect(rejected(economyBook(events))).toMatchObject({
      ok: false,
      error: { code: "STALE_AUTHORIZATION", fact: 204 },
    });
  });

  it("given the same loss operation twice when replaying then the receipt cannot remove a second sack", () => {
    const events = [split, loss, { ...loss, at: 4, fact: 260 }];
    expect(rejected(economyBook(events))).toMatchObject({
      ok: false,
      error: { code: "LEDGER_REFUSED", fact: 260 },
    });
  });
});

describe("singular assets over time (ECO-01)", () => {
  it("given a loaned tool when settling inheritance then title changes once and use runs to term", () => {
    const events = [lend, bequest, inherit];
    expect(read(events, 6).tools[0]).toMatchObject({ shares: [{ holder: 4, amount: 10000 }] });
    expect(read(events, 7).tools[0]).toMatchObject({
      shares: [
        { holder: 1, amount: 6000 },
        { holder: 4, amount: 4000 },
      ],
      use: { holder: 3, from: 5, until: 10 },
      custodian: 0,
    });
    expect(read(events, 10).tools[0]?.use).toBeNull();
  });

  it("given an inherited tool when repaired then its identity survives and one part leaves inventory", () => {
    const state = read([lend, bequest, inherit, repair]);
    expect(state.tools).toMatchObject([
      {
        id: 50,
        author: 4,
        quality: 9000,
        condition: 8000,
        custodian: 0,
        shares: [
          { holder: 1, amount: 6000 },
          { holder: 4, amount: 4000 },
        ],
      },
    ]);
    expect(state.losses).toMatchObject([{ cause: "REPAIR", origins: [{ root: 11, amount: 1 }] }]);
    expect(balanceOf(state.ledger, accountId(0), resourceId(2))).toBe(1);
  });

  it("given a loan in progress when starting maintenance then repair must wait for return", () => {
    expect(rejected(economyBook([lend, { ...repair, started: 9 }]))).toMatchObject({
      ok: false,
      error: { code: "INVALID_REPAIR" },
    });
  });

  it("given an executed assignment when settling the same document again then no new shares arise", () => {
    const events = [bequest, inherit, { ...inherit, fact: 300, at: 8 }];
    expect(rejected(economyBook(events))).toMatchObject({
      ok: false,
      error: { code: "INVALID_AUTHORIZATION", fact: 300 },
    });
  });

  it("given two assignments against one title when both settle then the second lacks shares", () => {
    const events = [
      bequest,
      { ...bequest, fact: 220, to: 3 },
      inherit,
      { ...inherit, fact: 221, authorization: 220 },
    ];
    expect(rejected(economyBook(events))).toMatchObject({
      ok: false,
      error: { code: "INSUFFICIENT_SHARES", fact: 221 },
    });
  });

  it("given an occupied building when sold then housing supplies its title and surviving use", () => {
    expect(read([], 14).buildings[0]?.rights).toContainEqual(
      expect.objectContaining({ kind: "TITLE", holder: 0 }),
    );
    expect(read([], 15).buildings[0]?.rights).toEqual(
      expect.arrayContaining([
        expect.objectContaining({ kind: "TITLE", holder: 4 }),
        expect.objectContaining({ kind: "USE", holder: 3 }),
        expect.objectContaining({ kind: "OCCUPANCY", holder: 1 }),
      ]),
    );
  });
});

describe("economic replay (ECO-01)", () => {
  it("given reversed events when importing JSON then the effective history has the same hash", () => {
    const events = [split, loss, ship, deliver, lend, bequest, inherit, repair];
    const restored: unknown = JSON.parse(JSON.stringify(economyBook([...events].reverse())));
    expect(hashState(value(economyAt(economyContext(), restored, instant(20))))).toBe(
      hashState(read(events)),
    );
  });

  it.each([
    { ...economyBook(), formatVersion: 2 },
    { ...economyBook(), label: "presentation" },
    economyBook([{ ...split, amount: 1.5 }]),
    economyBook([{ ...split, at: -1 }]),
    economyBook([{ ...bequest, to: 999 }]),
    economyBook([split, split]),
    { ...economyBook(), buildings: [...economyBook().buildings, ...economyBook().buildings] },
    { ...economyBook(), tools: [...economyBook().tools, ...economyBook().tools] },
  ])("given an invalid registry %# when importing then the request fails closed", (raw) => {
    expect(rejected(raw).ok).toBe(false);
  });
});

describe("economic provenance checks (ECO-01)", () => {
  it.each([0, 101])(
    "given an external fact %i when assigning it to a split then the id stays unique",
    (fact) => {
      expect(rejected(economyBook([{ ...split, fact }]))).toMatchObject({
        ok: false,
        error: { code: "DUPLICATE_FACT", fact },
      });
    },
  );

  it("given a loss at second zero when presenting it as opening stock then its missing root is detected", () => {
    const ctx = economyContext();
    const { ledger } = value(
      runLedgerOrders(ctx.ledger, { instant: instant(0), orders: [lossOrder(15, 0, 1, 1)] }),
    );
    const book = { ...economyBook(), lots: [{ ...grain, amount: 9 }, parts] };
    expect(economyAt({ ...ctx, ledger }, book, instant(0))).toMatchObject({
      ok: false,
      error: { code: "INVALID_CONTEXT" },
    });
  });

  it("given a current borrower when lending to another resident then the second grant is refused", () => {
    const other = { ...lend, to: 5, at: 9, until: 13, fact: 240 };
    expect(rejected(economyBook([lend, other]))).toMatchObject({
      ok: false,
      error: { code: "INVALID_USE", fact: 240 },
    });
  });

  it("given expiring parts when completing a repair at expiry then the material is unavailable", () => {
    const book = { ...economyBook([repair]), lots: [grain, { ...parts, until: 16 }] };
    expect(rejected(book)).toMatchObject({
      ok: false,
      error: { code: "INVALID_REPAIR", fact: 208 },
    });
  });
});

describe("material available to a repairer (ECO-01)", () => {
  const original = economyBook();
  const second = { ...repair, tool: 51, by: 1, operationId: 13, fact: 209 };
  const tools = [
    ...original.tools,
    ...original.tools.map((tool) => ({ ...tool, id: 51, custodian: 1 })),
  ];

  it("given parts and a tool behind a closed door when the custodian repairs then access is denied", () => {
    const ctx = economyContext();
    const initial = hashState(ctx.ledger);
    const book = {
      ...economyBook([repair]),
      tools: original.tools.map((tool) => ({ ...tool, place: 2 })),
      lots: [grain, { ...parts, place: 2 }],
    };
    expect(economyAt(ctx, book, instant(16))).toMatchObject({
      ok: false,
      error: { code: "INVALID_REPAIR", fact: 208 },
    });
    expect(hashState(ctx.ledger)).toBe(initial);
  });

  it("given two parts and two distinct repairers when both finish together then each can use one part", () => {
    const book = { ...economyBook([second, repair]), tools };
    const state = value(economyAt(economyContext(), book, instant(16)));
    expect(state.tools).toMatchObject([
      { id: 50, condition: 8000 },
      { id: 51, condition: 8000 },
    ]);
    expect(state.losses).toMatchObject([
      { fact: 208, origins: [{ root: 11, amount: 1 }] },
      { fact: 209, origins: [{ root: 11, amount: 1 }] },
    ]);
    expect(balanceOf(state.ledger, accountId(0), resourceId(2))).toBe(0);
  });

  it("given one remaining part when two repairs finish together then the second cannot spend it again", () => {
    const book = { ...economyBook([{ ...loss, lot: 11 }, repair, second]), tools };
    expect(rejected(book)).toMatchObject({
      ok: false,
      error: { code: "INVALID_REPAIR", fact: 209 },
    });
  });

  it("given a child lot formed after work began when selecting its piece then the repair fails", () => {
    const events = [
      { ...split, lot: 11, amount: 1, at: 13 },
      { ...repair, lot: 12 },
    ];
    expect(rejected(economyBook(events))).toMatchObject({
      ok: false,
      error: { code: "INVALID_REPAIR", fact: 208 },
    });
  });
});
