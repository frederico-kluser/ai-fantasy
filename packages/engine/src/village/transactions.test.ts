import { describe, expect, it } from "vitest";

import { TRANSACTION_TIE_BREAK_CAUSE, TRANSACTION_TIE_BREAK_PURPOSE } from "./transactions.ts";
import { instant } from "../../test/support/village.ts";
import {
  TEST_DRAW_KEY,
  balance,
  balanceOf,
  contract,
  effectId,
  holderOn,
  intention,
  receiptOf,
  reservationOf,
  reserveLine,
  resource,
  runTransactionError,
  runTransactionOk,
  shock,
  tieBreakOrder,
  transactionState,
  transferLine,
} from "../../test/support/village-transactions.ts";

describe("village transactions (TEM-04)", () => {
  it("given two claims for the last free room when resolving then one holds it and the other is refused by the named draw", () => {
    const seeded = runTransactionOk(transactionState({ resources: [resource(1, 4)] }), {
      instant: instant(100),
      intentions: [intention({ operationId: 1, lines: [reserveLine(1, 10, 3, 100, 200)] })],
    });
    const first = intention({ operationId: 2, lines: [reserveLine(1, 11, 1, 100, 200)] });
    const second = intention({ operationId: 3, lines: [reserveLine(1, 12, 1, 100, 200)] });

    const forward = runTransactionOk(seeded.state, {
      instant: instant(100),
      intentions: [first, second],
    });
    const backward = runTransactionOk(seeded.state, {
      instant: instant(100),
      intentions: [second, first],
    });
    const [winner, loser] = tieBreakOrder(
      TEST_DRAW_KEY,
      2,
      100,
      { operation: 2, holder: 11 },
      { operation: 3, holder: 12 },
    );

    expect(receiptOf(forward.state, winner.operation)).toMatchObject({
      status: "APPLIED",
      conflict: null,
    });
    expect(receiptOf(forward.state, loser.operation)).toMatchObject({
      status: "REFUSED",
      effects: [],
      conflict: {
        code: "SLOT_UNAVAILABLE",
        line: 0,
        resource: 1,
        required: 1,
        available: 0,
        blockingOperation: winner.operation,
      },
    });
    expect(
      forward.state.reservations.map((reservation) => [reservation.holder, reservation.quantity]),
    ).toEqual([
      [10, 3],
      [winner.holder, 1],
    ]);
    expect(reservationOf(forward.state, loser.holder)).toBeUndefined();
    expect(forward.state.draws.receipts).toHaveLength(1);
    expect(forward.state.draws.receipts[0]).toMatchObject({
      address: {
        domain: "TIE_BREAK",
        purpose: TRANSACTION_TIE_BREAK_PURPOSE,
        entity: 2,
        instant: 100,
        cause: TRANSACTION_TIE_BREAK_CAUSE,
        position: 0,
      },
      spec: { kind: "UNIFORM", bound: 2 },
    });
    expect(backward.state).toEqual(forward.state);
    expect(backward.issued).toEqual(forward.issued);
    expect(backward.effects).toEqual(forward.effects);
    expect(backward.draws).toEqual(forward.draws);
  });

  it("given a purchase submitted twice when resolving then the receipt is replayed without a second effect", () => {
    const state = transactionState({
      resources: [resource(1, 1)],
      balances: [balance(10, 20), balance(11, 0)],
    });
    const purchase = intention({
      operationId: 1,
      lines: [transferLine(10, 11, 5), reserveLine(1, 10, 1, 100, 200)],
    });
    const input = { instant: instant(100), intentions: [purchase] };

    const first = runTransactionOk(state, input);
    const second = runTransactionOk(first.state, input);

    expect(balanceOf(first.state, 10)).toBe(15);
    expect(balanceOf(first.state, 11)).toBe(5);
    expect(first.state.reservations).toHaveLength(1);
    expect(first.state.effects.map((effect) => effect.kind)).toEqual([
      "BALANCE",
      "BALANCE",
      "RESERVE",
    ]);
    expect(first.state.effects.map((effect) => effect.causes)).toEqual([
      [],
      [effectId(0)],
      [effectId(1)],
    ]);
    expect(second.issued).toEqual([]);
    expect(second.effects).toEqual([]);
    expect(second.draws).toEqual([]);
    expect(second.replayed).toEqual(first.state.receipts);
    expect(second.state).toEqual(first.state);
  });

  it("given the same operation id with different content when resolving then it conflicts without repeating effects", () => {
    const state = transactionState({
      resources: [resource(1, 1)],
      balances: [balance(10, 20), balance(11, 0)],
    });
    const purchase = intention({
      operationId: 1,
      lines: [transferLine(10, 11, 5), reserveLine(1, 10, 1, 100, 200)],
    });
    const first = runTransactionOk(state, { instant: instant(100), intentions: [purchase] });
    const changed = intention({
      operationId: 1,
      lines: [transferLine(10, 11, 6), reserveLine(1, 10, 1, 100, 200)],
    });

    const conflict = runTransactionOk(first.state, {
      instant: instant(100),
      intentions: [changed],
    });

    expect(conflict.replayed).toEqual([]);
    expect(conflict.issued).toHaveLength(1);
    expect(conflict.issued[0]).toMatchObject({
      operationId: 1,
      status: "CONFLICT",
      effects: [],
      conflict: {
        code: "OPERATION_CONFLICT",
        existingContentHash: receiptOf(first.state, 1)?.contentHash,
      },
    });
    expect(balanceOf(conflict.state, 10)).toBe(15);
    expect(conflict.state.effects).toEqual(first.state.effects);
    expect(conflict.state.reservations).toEqual(first.state.reservations);
    expect(conflict.state.draws).toEqual(first.state.draws);
    expect(conflict.state.receipts).toHaveLength(2);
  });

  it("given a transaction whose last shock would make a balance negative when resolving then it fails and the previous state stays intact", () => {
    const state = transactionState({
      resources: [resource(1, 1)],
      balances: [balance(10, 10)],
    });

    const failed = runTransactionError(state, {
      instant: instant(100),
      shocks: [shock(1, 10, 5), shock(3, 10, -100)],
      intentions: [intention({ operationId: 2, lines: [reserveLine(1, 10, 1, 100, 200)] })],
    });

    expect(failed).toMatchObject({
      code: "NEGATIVE_BALANCE",
      phase: "APPLY_SHOCKS",
      operationId: 3,
      account: 10,
      required: 100,
      available: 15,
    });
    expect(state.balances).toEqual([balance(10, 10)]);
    expect(state.effects).toEqual([]);
    expect(state.receipts).toEqual([]);
    expect(state.reservations).toEqual([]);
    expect(state.draws.receipts).toEqual([]);
    expect(state.instant).toBe(0);
  });

  it("given two families claiming one slot and a purchase failing on its last posting when the input is inverted then both orders match and leave no partial effect", () => {
    const state = transactionState({
      resources: [resource(1, 1)],
      balances: [balance(10, 0), balance(20, 0)],
    });
    const purchase = intention({
      operationId: 5,
      right: 2,
      lines: [reserveLine(1, 10, 1, 100, 200), transferLine(10, 20, 5)],
    });
    const family = intention({
      operationId: 6,
      right: 1,
      lines: [reserveLine(1, 12, 1, 100, 200)],
    });

    const forward = runTransactionOk(state, {
      instant: instant(100),
      intentions: [purchase, family],
    });
    const backward = runTransactionOk(state, {
      instant: instant(100),
      intentions: [family, purchase],
    });

    expect(forward.state).toEqual(backward.state);
    expect(forward.effects).toEqual(backward.effects);
    expect(forward.issued).toEqual(backward.issued);
    expect(receiptOf(forward.state, 5)).toMatchObject({
      status: "REFUSED",
      effects: [],
      conflict: { code: "INSUFFICIENT_BALANCE", line: 1, account: 10, required: 5, available: 0 },
    });
    expect(receiptOf(forward.state, 6)).toMatchObject({ status: "APPLIED" });
    expect(forward.state.reservations).toHaveLength(1);
    expect(reservationOf(forward.state, 12)).toMatchObject({
      resource: 1,
      quantity: 1,
      start: instant(100),
      end: instant(200),
    });
    expect(reservationOf(forward.state, 10)).toBeUndefined();
    expect(forward.state.balances).toEqual([balance(10, 0), balance(20, 0)]);
    expect(forward.state.effects.map((effect) => effect.kind)).toEqual(["RESERVE"]);
    expect(forward.state.effects[0]).toMatchObject({
      operationId: 6,
      phase: "ARBITRATE",
      causes: [],
    });
    expect(forward.state.draws.receipts).toEqual([]);
  });

  it("given claims that differ only in right, urgency, deadline or waiting when resolving then the stronger claim wins before the named draw", () => {
    const state = transactionState({
      resources: [
        resource(1, 1),
        resource(2, 1),
        resource(3, 1),
        resource(4, 1),
        resource(5, 1),
        resource(6, 1),
      ],
    });
    const [drawnHolder] = tieBreakOrder(TEST_DRAW_KEY, 18, 100, 108, 109);
    const outcome = runTransactionOk(state, {
      instant: instant(100),
      intentions: [
        intention({ operationId: 10, right: 2, lines: [reserveLine(1, 100, 1, 100, 200)] }),
        intention({ operationId: 11, right: 1, lines: [reserveLine(1, 101, 1, 100, 200)] }),
        intention({ operationId: 12, urgency: 2, lines: [reserveLine(2, 102, 1, 100, 200)] }),
        intention({ operationId: 13, urgency: 1, lines: [reserveLine(2, 103, 1, 100, 200)] }),
        intention({
          operationId: 14,
          deadline: 150,
          lines: [reserveLine(3, 104, 1, 100, 200)],
        }),
        intention({
          operationId: 15,
          deadline: 200,
          lines: [reserveLine(3, 105, 1, 100, 200)],
        }),
        intention({ operationId: 16, waiting: 9, lines: [reserveLine(4, 106, 1, 100, 200)] }),
        intention({ operationId: 17, waiting: 4, lines: [reserveLine(4, 107, 1, 100, 200)] }),
        intention({ operationId: 18, lines: [reserveLine(5, 108, 1, 100, 200)] }),
        intention({ operationId: 19, lines: [reserveLine(5, 109, 1, 100, 200)] }),
        intention({ operationId: 20, right: 0, lines: [reserveLine(6, 110, 1, 100, 200)] }),
      ],
    });

    expect(holderOn(outcome.state, 1)).toBe(100);
    expect(holderOn(outcome.state, 2)).toBe(102);
    expect(holderOn(outcome.state, 3)).toBe(104);
    expect(holderOn(outcome.state, 4)).toBe(106);
    expect(holderOn(outcome.state, 5)).toBe(drawnHolder);
    expect(holderOn(outcome.state, 6)).toBeNull();
    expect(receiptOf(outcome.state, 20)).toMatchObject({
      status: "REFUSED",
      conflict: { code: "NO_RIGHT" },
    });
    expect(outcome.state.draws.receipts).toHaveLength(1);
  });

  it("given a reservation ending at the current instant when resolving then the slot is released before a new holder and still blocks before the end", () => {
    const state = transactionState({ resources: [resource(1, 1)] });
    const before = runTransactionOk(state, {
      instant: instant(100),
      intentions: [intention({ operationId: 1, lines: [reserveLine(1, 10, 1, 100, 200)] })],
    });
    const blocked = runTransactionOk(before.state, {
      instant: instant(199),
      intentions: [intention({ operationId: 2, lines: [reserveLine(1, 11, 1, 199, 200)] })],
    });
    const released = runTransactionOk(blocked.state, {
      instant: instant(200),
      intentions: [intention({ operationId: 3, lines: [reserveLine(1, 11, 1, 200, 300)] })],
    });

    expect(receiptOf(blocked.state, 2)).toMatchObject({
      status: "REFUSED",
      conflict: { code: "SLOT_UNAVAILABLE" },
    });
    expect(holderOn(blocked.state, 1)).toBe(10);
    expect(holderOn(released.state, 1)).toBe(11);
    expect(released.state.reservations).toHaveLength(1);
    expect(released.state.effects.map((effect) => effect.kind)).toEqual([
      "RESERVE",
      "RELEASE",
      "RESERVE",
    ]);
    expect(released.state.effects[1]).toMatchObject({
      kind: "RELEASE",
      phase: "CLOSE_INTERVALS",
      operationId: null,
      causes: [effectId(0)],
      resource: 1,
      reservation: 0,
    });
    expect(released.state.effects[2]).toMatchObject({
      kind: "RESERVE",
      phase: "ARBITRATE",
      operationId: 3,
      causes: [],
      reservation: 1,
    });
  });

  it("given an intention citing an effect from an earlier phase when resolving then its first effect chains from that cause", () => {
    const state = transactionState({ balances: [balance(10, 20), balance(11, 0)] });

    const outcome = runTransactionOk(state, {
      instant: instant(100),
      shocks: [shock(1, 10, 5)],
      intentions: [
        intention({
          operationId: 2,
          cause: 0,
          lines: [transferLine(10, 11, 5)],
        }),
      ],
    });

    expect(outcome.state.effects.map((effect) => effect.kind)).toEqual([
      "BALANCE",
      "BALANCE",
      "BALANCE",
    ]);
    expect(outcome.state.effects[1]).toMatchObject({
      operationId: 2,
      account: 10,
      delta: -5,
      causes: [effectId(0)],
    });
    expect(outcome.state.effects[2]).toMatchObject({
      operationId: 2,
      account: 11,
      delta: 5,
      causes: [effectId(1)],
    });
    expect(balanceOf(outcome.state, 10)).toBe(20);
    expect(balanceOf(outcome.state, 11)).toBe(5);
  });

  it("given an intention that cites an effect only later arbitration would create when resolving then it fails as a future reference and changes nothing", () => {
    const state = transactionState({
      resources: [resource(1, 1)],
      balances: [balance(10, 20), balance(11, 0)],
    });

    const failed = runTransactionError(state, {
      instant: instant(100),
      intentions: [
        intention({ operationId: 1, lines: [reserveLine(1, 10, 1, 100, 200)] }),
        intention({
          operationId: 2,
          cause: 0,
          lines: [transferLine(10, 11, 5)],
        }),
      ],
    });

    expect(failed).toMatchObject({ code: "FUTURE_REFERENCE", operationId: 2, cause: 0 });
    expect(state.effects).toEqual([]);
    expect(state.receipts).toEqual([]);
    expect(state.reservations).toEqual([]);
    expect(state.draws.receipts).toEqual([]);
  });

  it("given a shock, valid contracts, an unpaid contract and an intention at one instant when resolving then the phases run in order and no balance is negative", () => {
    const state = transactionState({
      balances: [balance(30, 0), balance(31, 0)],
    });

    const outcome = runTransactionOk(state, {
      instant: instant(100),
      shocks: [shock(1, 30, 9)],
      contracts: [contract(2, 30, 31, 7), contract(3, 30, 31, 5)],
      intentions: [intention({ operationId: 4, lines: [transferLine(30, 31, 2)] })],
    });

    expect(balanceOf(outcome.state, 30)).toBe(0);
    expect(balanceOf(outcome.state, 31)).toBe(9);
    expect(outcome.state.effects.map((effect) => effect.phase)).toEqual([
      "APPLY_SHOCKS",
      "SETTLE_TRANSFERS",
      "SETTLE_TRANSFERS",
      "ASSESS_OVERDUE",
      "ARBITRATE",
      "ARBITRATE",
    ]);
    expect(outcome.state.effects.map((effect) => effect.kind)).toEqual([
      "BALANCE",
      "BALANCE",
      "BALANCE",
      "OVERDUE",
      "BALANCE",
      "BALANCE",
    ]);
    expect(receiptOf(outcome.state, 1)).toMatchObject({ status: "APPLIED" });
    expect(receiptOf(outcome.state, 2)).toMatchObject({
      status: "APPLIED",
      effects: [effectId(1), effectId(2)],
    });
    expect(receiptOf(outcome.state, 3)).toMatchObject({
      status: "OVERDUE",
      effects: [effectId(3)],
      conflict: null,
    });
    expect(outcome.state.effects[3]).toMatchObject({
      kind: "OVERDUE",
      phase: "ASSESS_OVERDUE",
      operationId: 3,
      debtor: 30,
      creditor: 31,
      amount: 5,
      causes: [],
    });
    expect(receiptOf(outcome.state, 4)).toMatchObject({ status: "APPLIED" });
  });
});
