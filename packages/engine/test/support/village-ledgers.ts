/**
 * Synthetic opening, orders and unwrap helpers for the village ledger tests
 * (LAR-04). The domestic case uses the two households of the LAR-01 fixture
 * and integers only; no clock, randomness, network or model is used.
 */
import type { Result } from "../../src/domain/result.ts";
import type { CivilDate } from "../../src/village/calendar.ts";
import type { HouseholdId, VillageFactId } from "../../src/village/ids.ts";
import {
  LEDGER_FORMAT_VERSION,
  createVillageLedger,
  runLedgerOrders,
  type LedgerError,
  type LedgerHolder,
  type LedgerOrder,
  type LedgerOutcome,
  type LedgerReservationId,
  type LoanOrder,
  type LossOrder,
  type ObligationId,
  type PaymentOrder,
  type ProductionOrder,
  type ReleaseOrder,
  type ReserveOrder,
  type TransferOrder,
  type VillageLedger,
  type VillageLedgerFoundation,
} from "../../src/village/ledger.ts";
import type { AccountId, OperationId, ResourceId } from "../../src/village/transaction-types.ts";
import { baseFoundation, householdId } from "./village-foundation.ts";
import { instant } from "./village.ts";

/** Day start used by the domestic payment. */
export const PAY_INSTANT = 86_400;

/** Day start used by the two simultaneous final payments. */
export const FINAL_INSTANT = 172_800;

/** Day on which the first loan is due, as a civil date. */
export const LOAN_DUE_DATE: CivilDate = { year: 1, month: 1, day: 16 };

/** Due instant resolved by TEM-01 from LOAN_DUE_DATE at instant zero. */
export const LOAN_DUE_INSTANT = 1_296_000;

export function accountId(value: number): AccountId {
  return value as AccountId;
}

export function resourceId(value: number): ResourceId {
  return value as ResourceId;
}

export function operationId(value: number): OperationId {
  return value as OperationId;
}

export function obligationId(value: number): ObligationId {
  return value as ObligationId;
}

export function reservationId(value: number): LedgerReservationId {
  return value as LedgerReservationId;
}

export function factId(value: number): VillageFactId {
  return value as VillageFactId;
}

/** A household holder from the two-family foundation. */
export function householdHolder(value: number): LedgerHolder {
  return { kind: "HOUSEHOLD", household: householdId(value) };
}

/** The opening document of the domestic case: two households, coin and food. */
export function ledgerOpening(): VillageLedgerFoundation {
  return {
    formatVersion: LEDGER_FORMAT_VERSION,
    accounts: [
      { account: accountId(0), holder: householdHolder(0) },
      { account: accountId(1), holder: householdHolder(1) },
    ],
    resources: [
      { resource: resourceId(0), kind: "CURRENCY" },
      { resource: resourceId(1), kind: "GOODS" },
    ],
    balances: [
      { account: accountId(0), resource: resourceId(0), amount: 20 },
      { account: accountId(0), resource: resourceId(1), amount: 10 },
      { account: accountId(1), resource: resourceId(0), amount: 130 },
    ],
  };
}

/** Unwraps a successful result in test support; a failure is a broken fixture. */
export function value<T, E>(result: Result<T, E>): T {
  if (!result.ok) throw new Error(String(result.error));
  return result.value;
}

/** Opens the domestic ledger from the two-family foundation. */
export function baseLedger(): VillageLedger {
  return value(createVillageLedger(baseFoundation(), ledgerOpening()));
}

export function productionOrder(
  operation: number,
  account: number,
  resource: number,
  amount: number,
): ProductionOrder {
  return {
    kind: "PRODUCTION",
    operationId: operationId(operation),
    account: accountId(account),
    resource: resourceId(resource),
    amount,
  };
}

export function lossOrder(
  operation: number,
  account: number,
  resource: number,
  amount: number,
): LossOrder {
  return {
    kind: "LOSS",
    operationId: operationId(operation),
    account: accountId(account),
    resource: resourceId(resource),
    amount,
  };
}

export function transferOrder(
  operation: number,
  from: number,
  to: number,
  resource: number,
  amount: number,
): TransferOrder {
  return {
    kind: "TRANSFER",
    operationId: operationId(operation),
    from: accountId(from),
    to: accountId(to),
    resource: resourceId(resource),
    amount,
  };
}

export function reserveOrder(
  operation: number,
  account: number,
  resource: number,
  quantity: number,
): ReserveOrder {
  return {
    kind: "RESERVE",
    operationId: operationId(operation),
    account: accountId(account),
    resource: resourceId(resource),
    quantity,
  };
}

export function releaseOrder(
  operation: number,
  reservation: number,
  quantity: number,
): ReleaseOrder {
  return {
    kind: "RELEASE",
    operationId: operationId(operation),
    reservation: reservationId(reservation),
    quantity,
  };
}

/** The first loan: 130 coin from household 1 to household 0 due on day 16. */
export function loanOrder(
  operation: number,
  creditor: number,
  debtor: number,
  amount: number,
): LoanOrder {
  return {
    kind: "LOAN",
    operationId: operationId(operation),
    creditor: accountId(creditor),
    debtor: accountId(debtor),
    resource: resourceId(0),
    amount,
    fact: factId(15),
    dueDate: LOAN_DUE_DATE,
  };
}

export function paymentOrder(operation: number, obligation: number, amount: number): PaymentOrder {
  return {
    kind: "PAYMENT",
    operationId: operationId(operation),
    obligation: obligationId(obligation),
    amount,
  };
}

/** Runs one batch and unwraps its outcome; a failure is a broken fixture. */
export function runLedgerOk(
  ledger: VillageLedger,
  at: number,
  orders: readonly LedgerOrder[],
): LedgerOutcome {
  return value(runLedgerOrders(ledger, { instant: instant(at), orders }));
}

/** Runs one batch and returns its typed failure. */
export function runLedgerError(
  ledger: VillageLedger,
  at: number,
  orders: readonly LedgerOrder[],
): LedgerError {
  const result = runLedgerOrders(ledger, { instant: instant(at), orders });
  if (result.ok) throw new Error("expected a ledger failure");
  return result.error;
}

/** The domestic ledger after the first loan of 130. */
export function ledgerAfterLoan(): VillageLedger {
  return runLedgerOk(baseLedger(), 0, [loanOrder(1, 1, 0, 130)]).ledger;
}

/** The domestic ledger after the loan and the partial payment of 60. */
export function ledgerAfterPartial(): VillageLedger {
  return runLedgerOk(ledgerAfterLoan(), PAY_INSTANT, [paymentOrder(2, 0, 60)]).ledger;
}

/** The household holder of the two-family foundation as a branded id type. */
export function householdOf(value: number): HouseholdId {
  return householdId(value);
}
