import { describe, expect, it } from "vitest";

import {
  accountLedger,
  balanceOf,
  checkVillageLedger,
  holderBalances,
  obligationLedger,
  parseVillageLedger,
  resourceLedger,
  reservedOf,
} from "./ledger.ts";
import { parseVillageLedgerFoundation } from "./ledger-schema.ts";
import {
  FINAL_INSTANT,
  LOAN_DUE_DATE,
  LOAN_DUE_INSTANT,
  PAY_INSTANT,
  accountId,
  baseLedger,
  householdHolder,
  ledgerAfterLoan,
  ledgerAfterPartial,
  ledgerOpening,
  lossOrder,
  obligationId,
  operationId,
  paymentOrder,
  productionOrder,
  releaseOrder,
  reserveOrder,
  reservationId,
  resourceId,
  runLedgerOk,
} from "../../test/support/village-ledgers.ts";

describe("village ledgers (LAR-04)", () => {
  it("given a creditor with 130 and a debtor with 20 when lending 130 then the boxes hold 150 and 0 and debt and right are 130", () => {
    const ledger = ledgerAfterLoan();

    expect(balanceOf(ledger, accountId(0), resourceId(0))).toBe(150);
    expect(balanceOf(ledger, accountId(1), resourceId(0))).toBe(0);
    expect(obligationLedger(ledger, obligationId(0))).toMatchObject({
      debt: 130,
      right: 130,
      obligation: {
        principal: 130,
        outstanding: 130,
        deadline: { dueDate: LOAN_DUE_DATE, due: LOAN_DUE_INSTANT },
      },
    });
  });

  it("given the debt of 130 when paying 60 then the boxes are 90 and 60 and debt and right are 70", () => {
    const ledger = ledgerAfterPartial();

    expect(balanceOf(ledger, accountId(0), resourceId(0))).toBe(90);
    expect(balanceOf(ledger, accountId(1), resourceId(0))).toBe(60);
    expect(obligationLedger(ledger, obligationId(0))).toMatchObject({
      debt: 70,
      right: 70,
      obligation: { principal: 130, outstanding: 70 },
    });
    expect(obligationLedger(ledger, obligationId(0))?.entries.map((entry) => entry.kind)).toEqual([
      "LOAN",
      "PAYMENT",
    ]);
  });

  it("given the partial payment when its receipt is sent again then the same receipt returns and balances and obligation stay", () => {
    const ledger = ledgerAfterPartial();
    const outcome = runLedgerOk(ledger, PAY_INSTANT, [paymentOrder(2, 0, 60)]);
    const original = ledger.receipts.find(
      (receipt) => receipt.operationId === operationId(2) && receipt.status === "APPLIED",
    );

    expect(outcome.issued).toEqual([]);
    expect(outcome.replayed).toEqual([original]);
    expect(outcome.ledger).toEqual(ledger);
    expect(balanceOf(outcome.ledger, accountId(0), resourceId(0))).toBe(90);
    expect(balanceOf(outcome.ledger, accountId(1), resourceId(0))).toBe(60);
    expect(obligationLedger(outcome.ledger, obligationId(0))?.debt).toBe(70);
  });

  it("given the payment of 60 when the same key carries 50 then the conflict is refused and balances and obligation stay", () => {
    const ledger = ledgerAfterPartial();
    const outcome = runLedgerOk(ledger, PAY_INSTANT, [paymentOrder(2, 0, 50)]);

    expect(outcome.issued).toHaveLength(1);
    expect(outcome.issued[0]).toMatchObject({
      status: "CONFLICT",
      conflict: { code: "OPERATION_CONFLICT" },
    });
    expect(balanceOf(outcome.ledger, accountId(0), resourceId(0))).toBe(90);
    expect(balanceOf(outcome.ledger, accountId(1), resourceId(0))).toBe(60);
    expect(obligationLedger(outcome.ledger, obligationId(0))?.debt).toBe(70);
  });

  it("given the outstanding 70 when two payments of 70 arrive together then one pays and the other is refused as settled", () => {
    const ledger = ledgerAfterPartial();
    const outcome = runLedgerOk(ledger, FINAL_INSTANT, [
      paymentOrder(11, 0, 70),
      paymentOrder(10, 0, 70),
    ]);
    const applied = outcome.issued.filter((receipt) => receipt.status === "APPLIED");
    const refused = outcome.issued.filter((receipt) => receipt.status === "REFUSED");

    expect(applied.map((receipt) => receipt.operationId)).toEqual([operationId(10)]);
    expect(refused.map((receipt) => receipt.conflict)).toEqual([
      { code: "OBLIGATION_SETTLED", obligation: obligationId(0) },
    ]);
    expect(balanceOf(outcome.ledger, accountId(0), resourceId(0))).toBe(20);
    expect(balanceOf(outcome.ledger, accountId(1), resourceId(0))).toBe(130);
    expect(obligationLedger(outcome.ledger, obligationId(0))).toMatchObject({ debt: 0, right: 0 });
  });

  it("given the final payment batch when its two orders arrive in reverse order then the ledger and receipts are identical", () => {
    const ledger = ledgerAfterPartial();
    const forward = runLedgerOk(ledger, FINAL_INSTANT, [
      paymentOrder(10, 0, 70),
      paymentOrder(11, 0, 70),
    ]);
    const reverse = runLedgerOk(ledger, FINAL_INSTANT, [
      paymentOrder(11, 0, 70),
      paymentOrder(10, 0, 70),
    ]);

    expect(reverse.ledger).toEqual(forward.ledger);
    expect(reverse.issued).toEqual(forward.issued);
  });

  it("given food with a reservation when a loss beyond the free quantity arrives then it is refused and the reservation remains", () => {
    const reserved = runLedgerOk(baseLedger(), 0, [reserveOrder(3, 0, 1, 4)]).ledger;
    const outcome = runLedgerOk(reserved, 0, [lossOrder(4, 0, 1, 8)]);

    expect(outcome.issued[0]).toMatchObject({
      status: "REFUSED",
      conflict: {
        code: "INSUFFICIENT_FREE",
        account: accountId(0),
        resource: resourceId(1),
        required: 8,
        available: 6,
        reserved: 4,
      },
    });
    expect(balanceOf(outcome.ledger, accountId(0), resourceId(1))).toBe(10);
    expect(reservedOf(outcome.ledger, accountId(0), resourceId(1))).toBe(4);
  });

  it("given reserved food when the reservation is released then the loss and production apply and the resource closes by source", () => {
    const reserved = runLedgerOk(baseLedger(), 0, [reserveOrder(3, 0, 1, 4)]).ledger;
    const released = runLedgerOk(reserved, 0, [releaseOrder(4, reservationId(0), 4)]).ledger;
    const lost = runLedgerOk(released, 0, [lossOrder(5, 0, 1, 8)]).ledger;
    const produced = runLedgerOk(lost, 0, [productionOrder(6, 0, 1, 5)]).ledger;
    const food = resourceLedger(produced).find((row) => row.resource === resourceId(1));

    expect(balanceOf(produced, accountId(0), resourceId(1))).toBe(7);
    expect(reservedOf(produced, accountId(0), resourceId(1))).toBe(0);
    expect(food).toMatchObject({ total: 7, externalIn: 15, externalOut: 8, closes: true });
    expect(food?.sources).toEqual([
      { source: "FOUNDATION", amount: 10 },
      { source: "PRODUCTION", amount: 5 },
    ]);
    expect(food?.sinks).toEqual([{ sink: "LOSS", amount: 8 }]);
    expect(checkVillageLedger(produced)).toEqual({ ok: true, value: produced });
  });

  it("given the table-proof ledger when reading the resource and family books then balances close and debt and right are addressable", () => {
    const ledger = ledgerAfterPartial();
    const coin = resourceLedger(ledger).find((row) => row.resource === resourceId(0));

    expect(coin).toMatchObject({ total: 150, externalIn: 150, externalOut: 0, closes: true });
    expect(coin?.accounts).toEqual([
      { account: accountId(0), balance: 90, reserved: 0, free: 90 },
      { account: accountId(1), balance: 60, reserved: 0, free: 60 },
    ]);
    expect(holderBalances(ledger, householdHolder(0))).toEqual([
      { resource: resourceId(0), amount: 90, reserved: 0, free: 90 },
      { resource: resourceId(1), amount: 10, reserved: 0, free: 10 },
    ]);
    expect(accountLedger(ledger, accountId(1))?.entries.map((entry) => entry.kind)).toEqual([
      "OPENING",
      "LOAN",
      "PAYMENT",
    ]);
    expect(accountLedger(ledger, accountId(0))?.obligations.map((item) => item.id)).toEqual([
      obligationId(0),
    ]);
  });

  it("given a serialized ledger when parsed again then the ledger is preserved", () => {
    const ledger = ledgerAfterPartial();
    const saved: unknown = JSON.parse(JSON.stringify(ledger));

    expect(parseVillageLedger(saved)).toEqual({ ok: true, value: ledger });
  });

  it("given an opening with an unknown version when parsed then it is refused as unsupported", () => {
    const raw = { ...ledgerOpening(), formatVersion: 2 };

    expect(parseVillageLedgerFoundation(raw)).toEqual({
      ok: false,
      error: { code: "UNSUPPORTED_LEDGER_VERSION" },
    });
  });

  it("given an opening with an extra field when parsed then the strict schema refuses it", () => {
    const raw = { ...ledgerOpening(), narrative: "not canonical" };

    expect(parseVillageLedgerFoundation(raw)).toEqual({
      ok: false,
      error: { code: "INVALID_LEDGER_FOUNDATION" },
    });
  });
});
