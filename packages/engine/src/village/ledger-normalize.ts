/**
 * Validation and content hashing of ledger orders (ADR 0043, LAR-04). Every
 * order receives a ledger content hash over its canonical fields, excluding
 * the operation key; a malformed order is INVALID_INPUT and aborts the batch.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { hashState } from "../session/hash.ts";
import { validDateShape } from "./calendar.ts";
import { ledgerFailure, isLedgerInt, isPositiveLedgerAmount } from "./ledger-shared.ts";
import type {
  LedgerError,
  LedgerOrder,
  LoanOrder,
  LossOrder,
  PaymentOrder,
  ProductionOrder,
  ReleaseOrder,
  ReserveOrder,
  TransferOrder,
} from "./ledger-types.ts";

/** An order after validation and content hashing. */
export type NormalizedLedgerOrder = LedgerOrder & { readonly contentHash: string };

function invalidInput(index: number, field: string): Result<never, LedgerError> {
  return err(ledgerFailure("INVALID_INPUT", { index, field }));
}

function normalizeProduction(
  raw: ProductionOrder,
  index: number,
): Result<NormalizedLedgerOrder, LedgerError> {
  if (!isLedgerInt(raw.account)) return invalidInput(index, "account");
  if (!isLedgerInt(raw.resource)) return invalidInput(index, "resource");
  if (!isPositiveLedgerAmount(raw.amount)) return invalidInput(index, "amount");
  const content = {
    kind: "PRODUCTION",
    account: raw.account,
    resource: raw.resource,
    amount: raw.amount,
  } as const;
  return ok({
    kind: "PRODUCTION",
    operationId: raw.operationId,
    contentHash: hashState(content),
    account: raw.account,
    resource: raw.resource,
    amount: raw.amount,
  });
}

function normalizeLoss(raw: LossOrder, index: number): Result<NormalizedLedgerOrder, LedgerError> {
  if (!isLedgerInt(raw.account)) return invalidInput(index, "account");
  if (!isLedgerInt(raw.resource)) return invalidInput(index, "resource");
  if (!isPositiveLedgerAmount(raw.amount)) return invalidInput(index, "amount");
  const content = {
    kind: "LOSS",
    account: raw.account,
    resource: raw.resource,
    amount: raw.amount,
  } as const;
  return ok({
    kind: "LOSS",
    operationId: raw.operationId,
    contentHash: hashState(content),
    account: raw.account,
    resource: raw.resource,
    amount: raw.amount,
  });
}

function normalizeTransfer(
  raw: TransferOrder,
  index: number,
): Result<NormalizedLedgerOrder, LedgerError> {
  if (!isLedgerInt(raw.from)) return invalidInput(index, "from");
  if (!isLedgerInt(raw.to)) return invalidInput(index, "to");
  if (!isLedgerInt(raw.resource)) return invalidInput(index, "resource");
  if (!isPositiveLedgerAmount(raw.amount)) return invalidInput(index, "amount");
  const content = {
    kind: "TRANSFER",
    from: raw.from,
    to: raw.to,
    resource: raw.resource,
    amount: raw.amount,
  } as const;
  return ok({
    kind: "TRANSFER",
    operationId: raw.operationId,
    contentHash: hashState(content),
    from: raw.from,
    to: raw.to,
    resource: raw.resource,
    amount: raw.amount,
  });
}

function normalizeReserve(
  raw: ReserveOrder,
  index: number,
): Result<NormalizedLedgerOrder, LedgerError> {
  if (!isLedgerInt(raw.account)) return invalidInput(index, "account");
  if (!isLedgerInt(raw.resource)) return invalidInput(index, "resource");
  if (!isPositiveLedgerAmount(raw.quantity)) return invalidInput(index, "quantity");
  const content = {
    kind: "RESERVE",
    account: raw.account,
    resource: raw.resource,
    quantity: raw.quantity,
  } as const;
  return ok({
    kind: "RESERVE",
    operationId: raw.operationId,
    contentHash: hashState(content),
    account: raw.account,
    resource: raw.resource,
    quantity: raw.quantity,
  });
}

function normalizeRelease(
  raw: ReleaseOrder,
  index: number,
): Result<NormalizedLedgerOrder, LedgerError> {
  if (!isLedgerInt(raw.reservation)) return invalidInput(index, "reservation");
  if (!isPositiveLedgerAmount(raw.quantity)) return invalidInput(index, "quantity");
  const content = {
    kind: "RELEASE",
    reservation: raw.reservation,
    quantity: raw.quantity,
  } as const;
  return ok({
    kind: "RELEASE",
    operationId: raw.operationId,
    contentHash: hashState(content),
    reservation: raw.reservation,
    quantity: raw.quantity,
  });
}

function normalizeLoan(raw: LoanOrder, index: number): Result<NormalizedLedgerOrder, LedgerError> {
  if (!isLedgerInt(raw.creditor)) return invalidInput(index, "creditor");
  if (!isLedgerInt(raw.debtor)) return invalidInput(index, "debtor");
  if (!isLedgerInt(raw.resource)) return invalidInput(index, "resource");
  if (!isPositiveLedgerAmount(raw.amount)) return invalidInput(index, "amount");
  if (!isLedgerInt(raw.fact)) return invalidInput(index, "fact");
  if (!validDateShape(raw.dueDate)) return invalidInput(index, "dueDate");
  const dueDate = { year: raw.dueDate.year, month: raw.dueDate.month, day: raw.dueDate.day };
  const content = {
    kind: "LOAN",
    creditor: raw.creditor,
    debtor: raw.debtor,
    resource: raw.resource,
    amount: raw.amount,
    fact: raw.fact,
    dueDate,
  } as const;
  return ok({
    kind: "LOAN",
    operationId: raw.operationId,
    contentHash: hashState(content),
    creditor: raw.creditor,
    debtor: raw.debtor,
    resource: raw.resource,
    amount: raw.amount,
    fact: raw.fact,
    dueDate,
  });
}

function normalizePayment(
  raw: PaymentOrder,
  index: number,
): Result<NormalizedLedgerOrder, LedgerError> {
  if (!isLedgerInt(raw.obligation)) return invalidInput(index, "obligation");
  if (!isPositiveLedgerAmount(raw.amount)) return invalidInput(index, "amount");
  const content = { kind: "PAYMENT", obligation: raw.obligation, amount: raw.amount } as const;
  return ok({
    kind: "PAYMENT",
    operationId: raw.operationId,
    contentHash: hashState(content),
    obligation: raw.obligation,
    amount: raw.amount,
  });
}

function normalizeKind(
  raw: LedgerOrder,
  index: number,
): Result<NormalizedLedgerOrder, LedgerError> {
  switch (raw.kind) {
    case "PRODUCTION":
      return normalizeProduction(raw, index);
    case "LOSS":
      return normalizeLoss(raw, index);
    case "TRANSFER":
      return normalizeTransfer(raw, index);
    case "RESERVE":
      return normalizeReserve(raw, index);
    case "RELEASE":
      return normalizeRelease(raw, index);
    case "LOAN":
      return normalizeLoan(raw, index);
    case "PAYMENT":
      return normalizePayment(raw, index);
    default:
      return invalidInput(index, "kind");
  }
}

/** Validates one order, checks the operation id and computes its content hash. */
export function normalizeLedgerOrder(
  raw: LedgerOrder,
  index: number,
): Result<NormalizedLedgerOrder, LedgerError> {
  if (!isLedgerInt(raw.operationId)) return invalidInput(index, "operationId");
  return normalizeKind(raw, index);
}

/** Validates every order of one batch in input order. */
export function normalizeLedgerOrders(
  orders: readonly LedgerOrder[],
): Result<readonly NormalizedLedgerOrder[], LedgerError> {
  const normalized: NormalizedLedgerOrder[] = [];
  for (const [index, raw] of orders.entries()) {
    const order = normalizeLedgerOrder(raw, index);
    if (!order.ok) return order;
    normalized.push(order.value);
  }
  return ok(normalized);
}
