import { describe, expect, it } from "vitest";

import { value } from "../../test/support/village.ts";
import { accountId, resourceId } from "../../test/support/village-ledgers.ts";
import {
  again,
  extra,
  grain,
  half,
  harvest,
  mill,
  milling,
  plan,
  shift,
  source,
  stock,
  tool,
  worker,
  workshop,
} from "../../test/support/village-production.ts";
import { balanceOf, checkVillageLedger, freeBalanceOf } from "./ledger.ts";
import { runVillageProduction } from "./index.ts";

function play(changes: object, reserved = 0) {
  return value(runVillageProduction(workshop(reserved), { ...plan, ...changes }));
}

function rejected(changes: object) {
  return runVillageProduction(workshop(), { ...plan, ...changes });
}

describe("physical production (ECO-02)", () => {
  it("given a finite poor harvest when asking for more then grain and waste close the source", () => {
    const result = play({ source: { ...source, yield: 6 }, orders: [harvest] });
    expect(result.sourceRemaining).toBe(0);
    expect(result.journal).toMatchObject([{ reserved: 10, consumed: 10, waste: 4, batches: 1 }]);
    expect(result.lots).toMatchObject([grain, { id: 10, resource: 1, amount: 6, account: 2 }]);
  });

  it("given work for three stages when baking then every kilogram and movement has a cause", () => {
    const result = play({});
    expect(result.journal).toMatchObject([
      { work: 100, minutes: 30, waste: 0 },
      { work: 101, minutes: 60, waste: 1, origins: [{ root: 10, amount: 10 }] },
      { work: 102, minutes: 30, waste: 1, origins: [{ root: 11, amount: 8 }] },
    ]);
    expect(result.lots).toMatchObject([
      grain,
      { id: 12, resource: 3, amount: 1 },
      { id: 13, resource: 4, amount: 7 },
    ]);
    expect(balanceOf(result.ledger, accountId(2), resourceId(4))).toBe(7);
    expect(result.pending).toHaveLength(3);
    expect(checkVillageLedger(result.ledger).ok).toBe(true);
  });

  it("given a stopped mill when interrupted halfway then all grain is free and time is carried", () => {
    const result = play({ orders: [half] });
    expect(result.journal).toMatchObject([
      { batches: 0, reserved: 20, released: 20, progress: 30 },
    ]);
    expect(result.lots).toMatchObject([grain]);
    expect(freeBalanceOf(result.ledger, accountId(2), resourceId(1))).toBe(20);
  });

  it("given a planned hour when work stops then payroll can distinguish terms and service", () => {
    const result = play({ routines: [worker(0, milling)], orders: [half] });
    expect(result.schedules).toMatchObject([
      { resident: 0, journal: [{ from: 30_600, chosen: { eventId: 101, seconds: 3600 } }] },
    ]);
    expect(result.pending).toMatchObject([
      { eventId: 101, at: 86_400, order: { operationId: 101, from: 2, to: 0, amount: 1 } },
    ]);
    expect(result.journal).toMatchObject([
      { work: 101, worker: 0, place: 3, account: 2, from: 30_600, until: 32_400, minutes: 30 },
    ]);
    expect(balanceOf(result.ledger, accountId(2), resourceId(0))).toBe(130);
    expect(balanceOf(result.ledger, accountId(0), resourceId(0))).toBe(0);
  });

  it("given thirty minutes saved when resuming for thirty then one lot is finished exactly once", () => {
    const result = play({ orders: [half, again] });
    expect(result.journal[1]).toMatchObject({
      minutes: 30,
      carried: 30,
      batches: 1,
      progress: 0,
      consumed: 10,
    });
    expect(result.lots).toMatchObject([
      { amount: 10 },
      { id: 14, amount: 8 },
      { id: 15, amount: 1 },
    ]);
    const replay = { ...again, work: 103, output: 16 };
    const routines = [worker(0, milling, extra, shift(103, 36_000, 37_800))];
    expect(rejected({ routines, orders: [half, again, replay] })).toMatchObject({
      error: { code: "INVALID_RESUME" },
    });
  });

  it("given a spilled input when stopping then the loss and the unused portion are disjoint", () => {
    const spill = { ...half, stop: { ...half.stop, loss: 3 } };
    const result = play({ orders: [spill] });
    expect(result.lots).toMatchObject([{ id: 8, amount: 17 }]);
    expect(result.journal).toMatchObject([
      { progress: 0, discarded: 3, released: 17, consumed: 0 },
    ]);
    expect(rejected({ orders: [{ ...spill, requested: 2 }] })).toMatchObject({ ok: false });
  });

  it("given two workers when racing for the last free grain then a recorded draw survives reordering", () => {
    const routines = [worker(0, milling), worker(4, shift(105, 30_600, 34_200))];
    const orders = [mill, { ...mill, work: 105, tool: 51, output: 16 }];
    const result = play({ routines, orders }, 10);
    expect(result.draws).toHaveLength(1);
    expect(result.refused).toMatchObject([{ reason: "INSUFFICIENT_STOCK" }]);
    expect(result.journal).toMatchObject([{ batches: 1, reserved: 10 }]);
    expect(freeBalanceOf(result.ledger, accountId(2), resourceId(1))).toBe(0);
    expect(play({ routines: routines.reverse(), orders: orders.reverse() }, 10)).toEqual(result);
  });

  it("given a worn mill when two batches fit the time then wear caps output and blocks reuse", () => {
    const inventory = { ...stock, tools: [{ ...tool, condition: 1500 }] };
    const routines = [worker(0, shift(101, 30_600, 37_800), shift(102, 37_800, 41_400))];
    const result = play({
      inventory,
      routines,
      orders: [mill, { ...mill, work: 102, output: 15 }],
    });
    expect(result.journal).toMatchObject([{ capacity: 1, batches: 1, consumed: 10, released: 10 }]);
    expect(result.tools).toMatchObject([{ condition: 500 }]);
    expect(result.refused).toMatchObject([{ reason: "NO_CAPACITY" }]);
  });

  it("given a borrowed tool when its custodian attempts milling then the grant prevails", () => {
    const events = [{ kind: "GRANT_USE", fact: 140, at: 0, tool: 50, by: 0, to: 4, until: 50_000 }];
    expect(play({ inventory: { ...stock, events }, orders: [mill] }).refused).toMatchObject([
      { reason: "NO_TOOL" },
    ]);
  });

  it("given a closed season when harvesting then the field remains untouched", () => {
    const result = play({ source: { ...source, until: 30_000 }, orders: [harvest] });
    expect(result.refused).toMatchObject([{ reason: "OUT_OF_SEASON" }]);
    expect(result.sourceRemaining).toBe(source.quantity);
  });

  it("given a foundation fact when reused for work then the identity collision is rejected", () => {
    const routines = [worker(0, shift(7, 30_600, 34_200))];
    expect(rejected({ routines, orders: [{ ...mill, work: 7 }] })).toMatchObject({
      error: { code: "INVALID_SHIFT" },
    });
  });

  it("given grain expiring at closing when milling then there is no usable product", () => {
    const inventory = { ...stock, lots: [{ ...grain, until: milling.until }] };
    const result = play({ inventory, orders: [mill] });
    expect(result.refused).toMatchObject([{ reason: "INSUFFICIENT_STOCK" }]);
    expect(result.ledger.receipts).toHaveLength(0);
  });

  it("given nine free kilograms when milling then another reservation prevents a full batch", () => {
    const result = play({ routines: [worker(0, milling)], orders: [mill] }, 11);
    expect(result.pending).toMatchObject([{ eventId: 101 }]);
    expect(result.journal).toEqual([]);
    expect(result.refused).toMatchObject([{ reason: "INSUFFICIENT_STOCK" }]);
    expect(result.lots).toMatchObject([grain]);
    expect(freeBalanceOf(result.ledger, accountId(2), resourceId(1))).toBe(9);
  });

  it.each([
    { orders: [mill, mill] },
    { orders: [{ ...mill, work: 300 }] },
    { routines: [worker(5, milling)], orders: [mill] },
    { orders: [{ ...mill, stop: { at: 35_000, loss: 0 } }] },
    { orders: [{ ...half, stop: { ...half.stop, loss: 21 } }] },
    { source: undefined },
    { resources: { ...plan.resources, food: 1 } },
    { orders: [{ ...mill, output: 8 }] },
  ])("given an invalid plan $0 when replaying then no draft is published", (changes) => {
    expect(rejected(changes).ok).toBe(false);
  });
});
