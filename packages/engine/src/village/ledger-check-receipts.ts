/**
 * Semantic validation of operation-keyed ledger receipts (ADR 0043, LAR-04).
 * Receipts are canonical by operation id and content hash, each operation has
 * at most one non-conflict receipt, applied receipts reference the exact entry
 * they produced and reservation counters match the applied reserve receipts.
 */
import { hashState } from "../session/hash.ts";
import {
  type LedgerEntry,
  type LedgerObligation,
  LEDGER_RECEIPT_KINDS,
  LEDGER_RECEIPT_STATUSES,
  type LedgerReceipt,
  type VillageLedger,
} from "./ledger-types.ts";
import { compareLedgerReceipts, invalidLedger, isLedgerInt } from "./ledger-shared.ts";

function receiptHeaderFailure(
  ledger: VillageLedger,
  receipt: LedgerReceipt,
): ReturnType<typeof invalidLedger> | null {
  const invalid =
    !isLedgerInt(receipt.operationId) ||
    typeof receipt.contentHash !== "string" ||
    !LEDGER_RECEIPT_KINDS.includes(receipt.kind) ||
    !LEDGER_RECEIPT_STATUSES.includes(receipt.status) ||
    !isLedgerInt(receipt.instant) ||
    receipt.instant > ledger.instant;
  return invalid ? invalidLedger("receipts") : null;
}

function receiptConflictFailure(receipt: LedgerReceipt): ReturnType<typeof invalidLedger> | null {
  if (receipt.status === "APPLIED") {
    return receipt.conflict === null ? null : invalidLedger("receipts");
  }
  const clean =
    receipt.entries.length === 0 && receipt.obligation === null && receipt.reservation === null;
  if (!clean || receipt.conflict === null) return invalidLedger("receipts");
  const operationConflict = receipt.conflict.code === "OPERATION_CONFLICT";
  return receipt.status === "CONFLICT"
    ? operationConflict
      ? null
      : invalidLedger("receipts")
    : operationConflict
      ? invalidLedger("receipts")
      : null;
}

function receiptReferenceFailure(
  ledger: VillageLedger,
  receipt: LedgerReceipt,
): ReturnType<typeof invalidLedger> | null {
  if (receipt.entries.some((id) => !isLedgerInt(id) || id >= ledger.entries.length)) {
    return invalidLedger("receipts");
  }
  if (receipt.obligation !== null && !isLedgerInt(receipt.obligation)) {
    return invalidLedger("receipts");
  }
  if (receipt.reservation !== null && !isLedgerInt(receipt.reservation)) {
    return invalidLedger("receipts");
  }
  return receiptConflictFailure(receipt);
}

function receiptShapeFailure(
  ledger: VillageLedger,
  receipt: LedgerReceipt,
): ReturnType<typeof invalidLedger> | null {
  return receiptHeaderFailure(ledger, receipt) ?? receiptReferenceFailure(ledger, receipt);
}

function receiptObligationFailure(receipt: LedgerReceipt): ReturnType<typeof invalidLedger> | null {
  const linked =
    receipt.kind === "LOAN" ||
    receipt.kind === "PAYMENT" ||
    receipt.kind === "CHARGE" ||
    receipt.kind === "FORGIVENESS";
  if (linked) {
    return receipt.obligation !== null && receipt.reservation === null
      ? null
      : invalidLedger("receipts");
  }
  return receipt.obligation === null && receipt.reservation === null
    ? null
    : invalidLedger("receipts");
}

function appliedReservationFailure(
  receipt: LedgerReceipt,
): ReturnType<typeof invalidLedger> | null {
  const held =
    receipt.entries.length === 0 && receipt.reservation !== null && receipt.obligation === null;
  return held ? null : invalidLedger("receipts");
}

/** Canonical identity for a controlled line, including the allocated part of the charge. */
export function allocationHash(entry: LedgerEntry) {
  const { kind, obligation, amount, from, to, resource, instant, allocation } = entry;
  return hashState({
    kind,
    obligation,
    amount,
    from,
    to,
    resource,
    instant,
    allocation: allocation ?? null,
  });
}

/** Keep the v1 loan identity and include any contract required to manage its rights. */
export function loanIdentity(debt: LedgerObligation) {
  const { creditor, debtor, resource, principal: amount, deadline, credit } = debt;
  const content = {
    kind: "LOAN",
    creditor,
    debtor,
    resource,
    amount,
    fact: deadline.id,
    dueDate: deadline.dueDate,
  };
  return hashState(credit ? { ...content, credit } : content);
}

function allocationMatches(ledger: VillageLedger, entry: LedgerEntry, receipt: LedgerReceipt) {
  if (entry.kind === "LOAN") {
    const debt = ledger.obligations[entry.obligation ?? -1];
    return debt !== undefined && receipt.contentHash === loanIdentity(debt);
  }
  return !entry.allocation || receipt.contentHash === allocationHash(entry);
}

function appliedMovementFailure(
  ledger: VillageLedger,
  receipt: LedgerReceipt,
): ReturnType<typeof invalidLedger> | null {
  if (receipt.entries.length !== 1) return invalidLedger("receipts");
  const entry = ledger.entries[receipt.entries[0] ?? -1];
  if (entry === undefined) return invalidLedger("receipts");
  const common =
    entry.kind === receipt.kind &&
    entry.instant === receipt.instant &&
    entry.operationId === receipt.operationId &&
    receipt.obligation === entry.obligation &&
    allocationMatches(ledger, entry, receipt);
  return common ? receiptObligationFailure(receipt) : invalidLedger("receipts");
}

function appliedEntryFailure(
  ledger: VillageLedger,
  receipt: LedgerReceipt,
): ReturnType<typeof invalidLedger> | null {
  if (receipt.kind === "RESERVE" || receipt.kind === "RELEASE") {
    return appliedReservationFailure(receipt);
  }
  return appliedMovementFailure(ledger, receipt);
}

function receiptAppliedFailure(
  ledger: VillageLedger,
  receipt: LedgerReceipt,
): ReturnType<typeof invalidLedger> | null {
  return receipt.status === "APPLIED" ? appliedEntryFailure(ledger, receipt) : null;
}

function receiptEntryFailure(
  ledger: VillageLedger,
  receipt: LedgerReceipt,
  seen: Set<number>,
): ReturnType<typeof invalidLedger> | null {
  const failure = receiptShapeFailure(ledger, receipt) ?? receiptAppliedFailure(ledger, receipt);
  if (failure !== null || receipt.status === "CONFLICT") return failure;
  if (seen.has(receipt.operationId)) return invalidLedger("receipts");
  seen.add(receipt.operationId);
  return null;
}

function receiptsOrderFailure(ledger: VillageLedger): ReturnType<typeof invalidLedger> | null {
  const seen = new Set<number>();
  let previous: LedgerReceipt | null = null;
  for (const receipt of ledger.receipts) {
    if (previous !== null && compareLedgerReceipts(previous, receipt) >= 0) {
      return invalidLedger("receipts");
    }
    previous = receipt;
    const failure = receiptEntryFailure(ledger, receipt, seen);
    if (failure !== null) return failure;
  }
  return null;
}

function reservationCounterFailure(
  ledger: VillageLedger,
  reservations: ReadonlySet<number>,
): ReturnType<typeof invalidLedger> | null {
  if (!isLedgerInt(ledger.nextReservation) || ledger.nextReservation !== reservations.size) {
    return invalidLedger("reservations");
  }
  const outOfRange = [...reservations].some((id) => id >= ledger.nextReservation);
  if (outOfRange) return invalidLedger("reservations");
  const activeOutOfRange = ledger.reservations.some((entry) => entry.id >= ledger.nextReservation);
  if (activeOutOfRange) return invalidLedger("reservations");
  const receiptOutOfRange = ledger.receipts.some(
    (receipt) => receipt.reservation !== null && receipt.reservation >= ledger.nextReservation,
  );
  return receiptOutOfRange ? invalidLedger("receipts") : null;
}

function reservationReceiptFailure(ledger: VillageLedger): ReturnType<typeof invalidLedger> | null {
  const reservations = new Set<number>();
  for (const receipt of ledger.receipts) {
    if (receipt.status !== "APPLIED" || receipt.kind !== "RESERVE") continue;
    if (receipt.reservation === null) return invalidLedger("receipts");
    if (reservations.has(receipt.reservation)) return invalidLedger("receipts");
    reservations.add(receipt.reservation);
  }
  return reservationCounterFailure(ledger, reservations);
}

function orphanEntryFailure(ledger: VillageLedger): ReturnType<typeof invalidLedger> | null {
  const applied = new Set<string>();
  for (const receipt of ledger.receipts) {
    if (receipt.status !== "APPLIED") continue;
    for (const entryId of receipt.entries) applied.add(`${receipt.operationId}:${entryId}`);
  }
  for (const entry of ledger.entries) {
    if (entry.kind === "OPENING") continue;
    if (entry.operationId === null || !applied.has(`${entry.operationId}:${entry.id}`)) {
      return invalidLedger("entries", { index: entry.id });
    }
  }
  return null;
}

/** Validates receipt order, shape, applied references, counters and orphans. */
export function receiptsFailure(ledger: VillageLedger): ReturnType<typeof invalidLedger> | null {
  return (
    receiptsOrderFailure(ledger) ?? reservationReceiptFailure(ledger) ?? orphanEntryFailure(ledger)
  );
}
