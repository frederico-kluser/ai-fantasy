/**
 * Reproducible domestic ledger for LAR-04. It reads the LAR-01 foundation and
 * the opening in eval/village/ledgers/domestic.json, parses both with the
 * public schemas and observes the first loan, partial payment, operation-key
 * replay and conflict, two simultaneous final payments, a loss of reserved
 * food and the resource closure by origin and destination. No clock,
 * randomness, network or model is used.
 */
import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";

import {
  balanceOf,
  checkVillageLedger,
  createVillageLedger,
  holderBalances,
  ledgerReport,
  obligationLedger,
  parseVillageFoundation,
  parseVillageLedger,
  parseVillageLedgerFoundation,
  resourceLedger,
  runLedgerOrders,
  freeBalanceOf,
  type AccountId,
  type CivilDate,
  type HouseholdId,
  type Instant,
  type LedgerHolder,
  type LedgerOrder,
  type LedgerOutcome,
  type LedgerReceipt,
  type LedgerReservationId,
  type LoanOrder,
  type LossOrder,
  type ObligationId,
  type OperationId,
  type PaymentOrder,
  type ProductionOrder,
  type ReleaseOrder,
  type ReserveOrder,
  type ResourceId,
  type VillageFoundation,
  type VillageLedger,
  type VillageLedgerFoundation,
  type VillageFactId,
} from "@ai-fantasy/engine";

const FOUNDATION_URL = new URL("../../eval/village/foundation/two-families.json", import.meta.url);
const LEDGER_URL = new URL("../../eval/village/ledgers/domestic.json", import.meta.url);

const PAY_INSTANT = 86_400;
const FINAL_INSTANT = 172_800;
const LOAN_DUE_DATE: CivilDate = { year: 1, month: 1, day: 16 };

function accountId(value: number): AccountId {
  return value as AccountId;
}

function resourceId(value: number): ResourceId {
  return value as ResourceId;
}

function operationId(value: number): OperationId {
  return value as OperationId;
}

function obligationId(value: number): ObligationId {
  return value as ObligationId;
}

function householdId(value: number): HouseholdId {
  return value as HouseholdId;
}

function factId(value: number): VillageFactId {
  return value as VillageFactId;
}

function reservationId(value: number): LedgerReservationId {
  return value as LedgerReservationId;
}

function instant(seconds: number): Instant {
  return seconds as Instant;
}

function householdHolder(value: number): LedgerHolder {
  return { kind: "HOUSEHOLD", household: householdId(value) };
}

/** Raw JSON document of the LAR-01 foundation fixture. */
export function loadFoundationRaw(): unknown {
  return JSON.parse(readFileSync(FOUNDATION_URL, "utf8"));
}

/** Raw JSON document of the domestic ledger opening. */
export function loadOpeningRaw(): unknown {
  return JSON.parse(readFileSync(LEDGER_URL, "utf8"));
}

/** Parses the LAR-01 foundation; an invalid fixture throws as broken input. */
export function loadFoundation(): VillageFoundation {
  const parsed = parseVillageFoundation(loadFoundationRaw());
  if (!parsed.ok) throw new Error(`invalid foundation fixture: ${parsed.error.code}`);
  return parsed.value;
}

/** Parses the domestic ledger opening; an invalid fixture throws as broken input. */
export function loadOpening(): VillageLedgerFoundation {
  const parsed = parseVillageLedgerFoundation(loadOpeningRaw());
  if (!parsed.ok) throw new Error(`invalid ledger opening fixture: ${parsed.error.code}`);
  return parsed.value;
}

function runOrders(
  ledger: VillageLedger,
  at: number,
  orders: readonly LedgerOrder[],
): LedgerOutcome {
  const result = runLedgerOrders(ledger, { instant: instant(at), orders });
  if (!result.ok) throw new Error(`ledger order failed: ${result.error.code}`);
  return result.value;
}

function firstReceipt(outcome: LedgerOutcome): LedgerReceipt {
  const receipt = outcome.issued[0];
  if (receipt === undefined) throw new Error("expected an issued receipt");
  return receipt;
}

function loanOrder(): LoanOrder {
  return {
    kind: "LOAN",
    operationId: operationId(1),
    creditor: accountId(1),
    debtor: accountId(0),
    resource: resourceId(0),
    amount: 130,
    fact: factId(15),
    dueDate: LOAN_DUE_DATE,
  };
}

function paymentOrder(operation: number, amount: number): PaymentOrder {
  return {
    kind: "PAYMENT",
    operationId: operationId(operation),
    obligation: obligationId(0),
    amount,
  };
}

function reserveOrder(): ReserveOrder {
  return {
    kind: "RESERVE",
    operationId: operationId(3),
    account: accountId(0),
    resource: resourceId(1),
    quantity: 4,
  };
}

function lossOrder(operation: number, amount: number): LossOrder {
  return {
    kind: "LOSS",
    operationId: operationId(operation),
    account: accountId(0),
    resource: resourceId(1),
    amount,
  };
}

function releaseOrder(): ReleaseOrder {
  return {
    kind: "RELEASE",
    operationId: operationId(5),
    reservation: reservationId(0),
    quantity: 4,
  };
}

function productionOrder(): ProductionOrder {
  return {
    kind: "PRODUCTION",
    operationId: operationId(7),
    account: accountId(0),
    resource: resourceId(1),
    amount: 5,
  };
}

function boxes(ledger: VillageLedger): readonly number[] {
  return [
    balanceOf(ledger, accountId(0), resourceId(0)),
    balanceOf(ledger, accountId(1), resourceId(0)),
  ];
}

function loanEvidence(base: VillageLedger) {
  const outcome = runOrders(base, 0, [loanOrder()]);
  const book = obligationLedger(outcome.ledger, obligationId(0));
  if (book === null) throw new Error("expected the first obligation");
  return {
    ledger: outcome.ledger,
    evidence: {
      debtor: balanceOf(outcome.ledger, accountId(0), resourceId(0)),
      creditor: balanceOf(outcome.ledger, accountId(1), resourceId(0)),
      debt: book.debt,
      right: book.right,
      dueDate: book.obligation.deadline.dueDate,
      due: book.obligation.deadline.due,
    },
  };
}

function replayReturnsOriginal(replay: LedgerOutcome, original: LedgerReceipt): boolean {
  const same =
    replay.issued.length === 0 &&
    replay.replayed.length === 1 &&
    isDeepStrictEqual(replay.replayed[0], original);
  return same;
}

function conflictKeeps(conflict: VillageLedger, partial: VillageLedger): boolean {
  const boxesKept = isDeepStrictEqual(boxes(conflict), boxes(partial));
  const debtKept =
    obligationLedger(conflict, obligationId(0))?.debt ===
    obligationLedger(partial, obligationId(0))?.debt;
  return boxesKept && debtKept;
}

function tableProof(loan: VillageLedger) {
  const partial = runOrders(loan, PAY_INSTANT, [paymentOrder(2, 60)]);
  const replay = runOrders(partial.ledger, PAY_INSTANT, [paymentOrder(2, 60)]);
  const conflict = runOrders(partial.ledger, PAY_INSTANT, [paymentOrder(2, 50)]);
  const book = obligationLedger(partial.ledger, obligationId(0));
  const receipt = firstReceipt(conflict);
  const original = firstReceipt(partial);
  return {
    ledger: partial.ledger,
    evidence: {
      boxes: boxes(partial.ledger),
      debt: book?.debt ?? null,
      right: book?.right ?? null,
      replayReturnsSameReceipt: replayReturnsOriginal(replay, original),
      replayKeepsLedger: isDeepStrictEqual(replay.ledger, partial.ledger),
      conflictStatus: receipt.status,
      conflictCode: receipt.conflict?.code ?? null,
      conflictKeeps: conflictKeeps(conflict.ledger, partial.ledger),
      conflictReceiptOriginal: {
        operationId: original.operationId,
        contentHash: original.contentHash,
      },
      conflictReceiptNew: { operationId: receipt.operationId, contentHash: receipt.contentHash },
    },
  };
}

function simultaneousEvidence(partial: VillageLedger) {
  const outcome = runOrders(partial, FINAL_INSTANT, [paymentOrder(10, 70), paymentOrder(11, 70)]);
  const applied = outcome.issued.filter((receipt) => receipt.status === "APPLIED");
  const refused = outcome.issued.filter((receipt) => receipt.status === "REFUSED");
  const book = obligationLedger(outcome.ledger, obligationId(0));
  return {
    applied: applied.map((receipt) => receipt.operationId),
    refused: refused.map((receipt) => receipt.conflict?.code ?? null),
    boxes: boxes(outcome.ledger),
    debt: book?.debt ?? null,
    right: book?.right ?? null,
  };
}

function foodEvidence(base: VillageLedger) {
  const reserved = runOrders(base, 0, [reserveOrder()]);
  const refused = runOrders(reserved.ledger, 0, [lossOrder(4, 8)]);
  const released = runOrders(reserved.ledger, 0, [releaseOrder()]);
  const lost = runOrders(released.ledger, 0, [lossOrder(6, 8)]);
  const produced = runOrders(lost.ledger, 0, [productionOrder()]);
  const refusal = firstReceipt(refused);
  const row = resourceLedger(produced.ledger).find((entry) => entry.resource === resourceId(1));
  return {
    reservedFree: freeBalanceOf(reserved.ledger, accountId(0), resourceId(1)),
    refusalStatus: refusal.status,
    refusal: refusal.conflict,
    balanceAfterRefusal: balanceOf(refused.ledger, accountId(0), resourceId(1)),
    balanceAfterReleaseAndLoss: balanceOf(lost.ledger, accountId(0), resourceId(1)),
    balanceAfterProduction: balanceOf(produced.ledger, accountId(0), resourceId(1)),
    report: row ?? null,
  };
}

function closureEvidence(partial: VillageLedger) {
  const report = ledgerReport(partial);
  const parsed = parseVillageLedger(JSON.parse(JSON.stringify(partial)) as unknown);
  const checked = checkVillageLedger(partial);
  return {
    coin: report.resources.find((row) => row.resource === resourceId(0)) ?? null,
    obligations: report.obligations,
    reportCloses: report.closes,
    checkOk: checked.ok,
    roundTrip: parsed.ok && isDeepStrictEqual(parsed.value, partial),
    familyBalances: holderBalances(partial, householdHolder(0)),
  };
}

/** Observed evidence of the domestic ledger cases. */
export function observeVillageLedgers() {
  const foundation = loadFoundation();
  const opening = loadOpening();
  const base = createVillageLedger(foundation, opening);
  if (!base.ok) throw new Error(`opening failed: ${base.error.code}`);
  const loan = loanEvidence(base.value);
  const table = tableProof(loan.ledger);
  return {
    opening: {
      accounts: opening.accounts.length,
      resources: opening.resources.length,
      balances: opening.balances.length,
    },
    loan: loan.evidence,
    tableProof: table.evidence,
    simultaneous: simultaneousEvidence(table.ledger),
    food: foodEvidence(base.value),
    closure: closureEvidence(table.ledger),
  };
}

/* v8 ignore start -- @preserve: command entry point, run by node scripts/eval/village-ledgers.ts */
if (import.meta.main) {
  console.log(JSON.stringify(observeVillageLedgers(), null, 2));
}
/* v8 ignore stop -- @preserve */
