import { describe, expect, it } from "vitest";

import { value } from "../../test/support/village.ts";
import { CARE, registry } from "../../test/support/village-health.ts";
import { accountId, resourceId } from "../../test/support/village-ledgers.ts";
import {
  assignment,
  dismissal,
  family,
  illness,
  member,
  offer,
  payroll,
  payrollContext,
  reply,
  second,
  shop,
  unit,
} from "../../test/support/village-payroll.ts";
import { again, mill } from "../../test/support/village-production.ts";
import { balanceOf, checkVillageLedger, freeBalanceOf } from "./ledger.ts";
import { runVillagePayroll } from "./index.ts";

function settle(changes: object = {}, cash = 130, reserved = 0) {
  return value(runVillagePayroll(payrollContext(cash, reserved), { ...payroll, ...changes }));
}

describe("employment and payroll (ECO-03)", () => {
  it("given accepted terms when work completes then only the operator pays the worker's household", () => {
    const result = settle();
    expect(result.contracts).toMatchObject([
      { id: 201, offer: 200, worker: 0, perMinute: 2, exit: null },
    ]);
    expect(result.activity).toMatchObject([
      { work: 101, contract: 201, minutes: 60, reason: "COMPLETED" },
    ]);
    expect(result.production.journal).toMatchObject([{ work: 101, batches: 1, minutes: 60 }]);
    expect(result.wages).toMatchObject([
      {
        work: 101,
        contract: 201,
        minutes: 60,
        paidMinutes: 60,
        earned: 120,
        paid: 120,
        arrears: 0,
      },
    ]);
    expect(result.ledger.entries.at(-1)).toMatchObject({
      kind: "TRANSFER",
      instant: 86_400,
      amount: 120,
      operationId: result.wages[0]?.operationId,
    });
    expect(balanceOf(result.ledger, accountId(0), resourceId(0))).toBe(125);
    expect(balanceOf(result.ledger, accountId(2), resourceId(0))).toBe(10);
    expect(checkVillageLedger(result.ledger).ok).toBe(true);
  });

  it("given illness halfway through milling when closing then only actual work earns wages and no grain is lost", () => {
    const result = settle({ health: registry([illness]) });
    expect(result.activity).toMatchObject([
      { workedUntil: 32_400, minutes: 30, reason: "UNAVAILABLE" },
    ]);
    expect(result.production.journal).toMatchObject([{ progress: 30, batches: 0, released: 20 }]);
    expect(result.wages).toMatchObject([{ earned: 60, paid: 60 }]);
    expect(freeBalanceOf(result.ledger, accountId(2), resourceId(1))).toBe(20);
  });

  it("given recovery and a second half shift when resuming then the carried minutes earn no second wage", () => {
    const health = registry([illness]);
    const changes = {
      health,
      shifts: [assignment, second],
      workshop: { ...shop, orders: [mill, again] },
    };
    const result = settle(changes);
    expect(result.production.journal[1]).toMatchObject({ batches: 1, minutes: 30, carried: 30 });
    expect(result.wages).toMatchObject([
      { work: 101, paid: 60 },
      { work: 102, paid: 60 },
    ]);
    expect(
      settle({
        health,
        shifts: [second, assignment],
        workshop: { ...shop, orders: [again, mill] },
      }),
    ).toEqual(result);
  });

  it("given a care reservation when it begins then the remaining work earns no wage", () => {
    const care = { ...CARE, from: 32_400, until: 35_400, received: null };
    const result = settle({ health: registry([], [care]) });
    expect(result.activity).toMatchObject([{ workedUntil: 32_400, minutes: 30, reason: "CARE" }]);
    expect(result.wages).toMatchObject([{ earned: 60 }]);
  });

  it("given care reserved across adjacent shifts when it starts then work stays unavailable at the next opening", () => {
    const care = { ...CARE, from: 32_400, until: 35_400, received: null };
    const workshop = { ...shop, orders: [mill, { ...mill, work: 102, output: 14 }] };
    const result = settle({ health: registry([], [care]), shifts: [assignment, second], workshop });
    expect(result.activity).toMatchObject([
      { work: 101, minutes: 30, reason: "CARE" },
      { work: 102, minutes: 0, reason: "CARE" },
    ]);
    expect(result.wages).toMatchObject([{ paid: 60 }]);
  });

  it("given late care conflicting with work when opening the next shift then the rejected booking takes no further time", () => {
    const care = { ...CARE, bookedAt: 31_500, from: 32_400, until: 35_400, received: null };
    const workshop = { ...shop, orders: [mill, { ...mill, work: 102, output: 14 }] };
    const result = settle(
      { health: registry([], [care]), shifts: [assignment, second], workshop },
      180,
    );
    expect(result.activity).toMatchObject([
      { work: 101, minutes: 60, reason: "COMPLETED" },
      { work: 102, minutes: 30, reason: "COMPLETED" },
    ]);
    expect(result.wages).toMatchObject([{ paid: 120 }, { paid: 60 }]);
  });

  it("given an earlier health cutoff when a later spill is cancelled then the original grain is intact", () => {
    const order = { ...mill, stop: { at: 33_000, loss: 3 } };
    const result = settle({ health: registry([illness]), workshop: { ...shop, orders: [order] } });
    expect(result.production.journal).toMatchObject([{ minutes: 30, discarded: 0, released: 20 }]);
  });

  it("given two employees sharing employer cash when both finish then withdrawals and outstanding rights reconcile", () => {
    const offers = [offer, { ...offer, fact: 220, worker: 4 }];
    const replies = [reply, { ...reply, fact: 221, offer: 220 }];
    const workers = [member, { ...member, resident: 4, account: 1 }];
    const shifts = [assignment, { ...assignment, contract: 221, work: 105 }];
    const first = { ...mill, requested: 10 };
    const orders = [first, { ...first, tool: 51, work: 105, output: 14 }];
    const result = settle({ offers, replies, workers, shifts, workshop: { ...shop, orders } });
    expect(result.wages).toMatchObject([
      { work: 101, paid: 120, arrears: 0, household: 0 },
      { work: 105, paid: 10, arrears: 110, household: 1 },
    ]);
    expect(result.outstanding).toMatchObject([
      { account: 1, receivable: 110 },
      { account: 2, payable: 110 },
    ]);
    expect(balanceOf(result.ledger, accountId(2), resourceId(0))).toBe(0);
  });

  it("given high fatigue when the urgency threshold is reached then the shift ends early", () => {
    const levels = { ...member.levels, fatigue: 7200 };
    const result = settle({ workers: [{ ...member, levels }] });
    expect(result.activity).toMatchObject([{ workedUntil: 32_400, minutes: 30, reason: "URGENT" }]);
  });

  it("given no employer cash when employment ends after service then the two sides of the wage survive", () => {
    const result = settle({ exits: [{ ...dismissal, at: 36_000 }] }, 0);
    expect(result.contracts).toMatchObject([{ id: 201, exit: { kind: "DISMISSAL", at: 36_000 } }]);
    expect(result.production.journal).toMatchObject([{ batches: 1 }]);
    expect(result.wages).toMatchObject([
      { paid: 0, arrears: 120, operationId: null, employer: 2, household: 0 },
    ]);
    expect(result.outstanding).toEqual([
      { account: 0, resource: 0, payable: 0, receivable: 120 },
      { account: 2, resource: 0, payable: 120, receivable: 0 },
    ]);
    expect(balanceOf(result.ledger, accountId(0), resourceId(0))).toBe(5);
    expect(balanceOf(result.ledger, accountId(2), resourceId(0))).toBe(0);
  });

  it("given reserved funds when closing a partial payroll then only complete affordable minutes are paid", () => {
    const result = settle({}, 130, 75);
    expect(result.wages).toMatchObject([{ earned: 120, paidMinutes: 27, paid: 54, arrears: 66 }]);
    expect(freeBalanceOf(result.ledger, accountId(2), resourceId(0))).toBe(1);
    expect(result.outstanding).toMatchObject([{ receivable: 66 }, { payable: 66 }]);
  });

  it("given dismissal mid shift when closing then previously performed service survives dismissal", () => {
    const result = settle({ exits: [dismissal] }, 10);
    expect(result.activity).toMatchObject([{ reason: "TERMINATED", minutes: 30 }]);
    expect(result.wages).toMatchObject([{ earned: 60, paid: 10, arrears: 50 }]);
    expect(result.production.journal).toMatchObject([{ batches: 0, progress: 30 }]);
  });

  it("given an exit 1817 seconds into work when reconciling the cut then exactly one wage covers thirty minutes", () => {
    const result = settle({ exits: [{ ...dismissal, at: 32_417 }] }, 10);
    expect(result.activity).toMatchObject([
      { work: 101, contract: 201, seconds: 1817, workedUntil: 32_417, minutes: 30 },
    ]);
    expect(result.production.journal).toMatchObject([{ work: 101, until: 32_417, batches: 0 }]);
    expect(result.wages).toMatchObject([
      { work: 101, contract: 201, earned: 60, paid: 10, arrears: 50 },
    ]);
  });

  it("given family work when the mill delivers then production has time but no debt or payment", () => {
    const result = settle({ offers: [family] }, 0);
    expect(result.production.journal).toMatchObject([{ minutes: 60, batches: 1 }]);
    expect(result.wages).toEqual([]);
    expect(result.outstanding).toEqual([]);
    expect(result.ledger).toEqual(result.production.ledger);
  });

  it.each([
    { changes: { shifts: [{ ...assignment, present: false }] }, reason: "ABSENT" },
    { changes: { health: registry([{ ...illness, from: 30_600 }]) }, reason: "UNAVAILABLE" },
    {
      changes: { exits: [{ ...dismissal, at: 30_600, kind: "RESIGNATION" }] },
      reason: "TERMINATED",
    },
    { changes: { workshop: { ...shop, orders: [{ ...mill, lot: 99 }] } }, reason: "MATERIAL" },
  ])(
    "given a shift blocked by $reason when closing then there is no paid or productive time",
    ({ changes, reason }) => {
      const result = settle(changes);
      expect(result.activity).toMatchObject([{ minutes: 0, reason }]);
      expect(result.production.journal).toEqual([]);
      expect(result.wages).toEqual([]);
    },
  );

  it.each([
    { replies: [{ ...reply, accepted: false }] },
    { replies: [reply, { ...reply, fact: 204 }] },
    { replies: [{ ...reply, at: 20_000 }] },
    { shifts: [assignment, assignment] },
    {
      shifts: [assignment, { ...second, from: 34_199 }],
      workshop: { ...shop, orders: [mill, again] },
    },
    { shifts: [{ ...assignment, contract: 400 }] },
    { workers: [{ ...member, resident: 4, account: 1 }], offers: [{ ...family, worker: 4 }] },
    { workers: [{ ...member, resident: 5, account: 1 }], offers: [{ ...offer, worker: 5 }] },
    { units: [{ ...unit, account: 0 }] },
    { offers: [{ ...offer, perMinute: 0 }] },
    { offers: [{ ...offer, perMinute: 4_294_967_295 }] },
    { health: registry([{ ...illness, fact: 201 }]) },
    { exits: [dismissal, { ...dismissal, fact: 300 }] },
    { workshop: { ...shop, orders: [] } },
  ])("given inconsistent employment $0 when replaying then no ledger escapes", (changes) => {
    expect(runVillagePayroll(payrollContext(), { ...payroll, ...changes }).ok).toBe(false);
  });
});
