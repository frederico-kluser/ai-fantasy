/**
 * Application of one ledger order to a private draft (ADR 0043, LAR-04). Every
 * check runs before the draft changes; a refused order returns its conflict
 * and leaves balances, reservations, obligations, entries and receipts intact.
 */
import { contractDeadline } from "./events.ts";
import type { CalendarSet } from "./calendar.ts";
import {
  appendLedgerEntry,
  balanceOfDraft,
  setDraftBalance,
  takeObligationId,
  takeReservationId,
  type LedgerDraft,
} from "./ledger-draft.ts";
import type {
  LedgerAccount,
  LedgerConflict,
  LedgerEntryId,
  LedgerResource,
  LedgerReservationId,
  LoanOrder,
  LossOrder,
  ObligationId,
  PaymentOrder,
  ProductionOrder,
  ReleaseOrder,
  ReserveOrder,
  TransferOrder,
} from "./ledger-types.ts";
import {
  accountConflict,
  creditConflict,
  resourceConflict,
  sourceConflict,
} from "./ledger-conflicts.ts";
import { ledgerResourceKind } from "./ledger-shared.ts";

/** Draft and immutable vocabulary of one ledger batch. */
export interface LedgerApplyContext {
  readonly calendar: CalendarSet;
  readonly accounts: readonly LedgerAccount[];
  readonly resources: readonly LedgerResource[];
  readonly draft: LedgerDraft;
}

/** Result of applying one order: record ids or the expected conflict. */
export type LedgerApplyResult =
  | {
      readonly applied: true;
      readonly entries: readonly LedgerEntryId[];
      readonly obligation: ObligationId | null;
      readonly reservation: LedgerReservationId | null;
    }
  | { readonly applied: false; readonly conflict: LedgerConflict };

function applied(
  entries: readonly LedgerEntryId[],
  obligation: ObligationId | null = null,
  reservation: LedgerReservationId | null = null,
): LedgerApplyResult {
  return { applied: true, entries, obligation, reservation };
}

function refused(conflict: LedgerConflict): LedgerApplyResult {
  return { applied: false, conflict };
}

function appendMove(
  context: LedgerApplyContext,
  order: ProductionOrder | LossOrder | TransferOrder,
  from: Parameters<typeof appendLedgerEntry>[1]["from"],
  to: Parameters<typeof appendLedgerEntry>[1]["to"],
): LedgerEntryId {
  const draft = context.draft;
  const entry = appendLedgerEntry(draft, {
    instant: draft.instant,
    operationId: order.operationId,
    line: 0,
    kind: order.kind,
    resource: order.resource,
    amount: order.amount,
    from,
    to,
    obligation: null,
  });
  return entry.id;
}

function applyProduction(context: LedgerApplyContext, order: ProductionOrder): LedgerApplyResult {
  const failure =
    accountConflict(context.accounts, order.account) ??
    resourceConflict(context.resources, order.resource) ??
    creditConflict(context.draft, order.account, order.resource, order.amount);
  if (failure !== null) return refused(failure);
  const draft = context.draft;
  const next = balanceOfDraft(draft, order.account, order.resource) + order.amount;
  setDraftBalance(draft, order.account, order.resource, next);
  const entry = appendMove(
    context,
    order,
    { kind: "SOURCE", source: "PRODUCTION" },
    { kind: "ACCOUNT", account: order.account },
  );
  return applied([entry]);
}

function applyLoss(context: LedgerApplyContext, order: LossOrder): LedgerApplyResult {
  const failure =
    accountConflict(context.accounts, order.account) ??
    resourceConflict(context.resources, order.resource) ??
    sourceConflict(context.draft, order.account, order.resource, order.amount);
  if (failure !== null) return refused(failure);
  const draft = context.draft;
  const next = balanceOfDraft(draft, order.account, order.resource) - order.amount;
  setDraftBalance(draft, order.account, order.resource, next);
  const entry = appendMove(
    context,
    order,
    { kind: "ACCOUNT", account: order.account },
    { kind: "SINK", sink: "LOSS" },
  );
  return applied([entry]);
}

function applyTransfer(context: LedgerApplyContext, order: TransferOrder): LedgerApplyResult {
  const failure =
    accountConflict(context.accounts, order.from) ??
    accountConflict(context.accounts, order.to) ??
    resourceConflict(context.resources, order.resource);
  if (failure !== null) return refused(failure);
  if (order.from === order.to) {
    return refused({ code: "SELF_TRANSFER", account: order.from });
  }
  const funds =
    sourceConflict(context.draft, order.from, order.resource, order.amount) ??
    creditConflict(context.draft, order.to, order.resource, order.amount);
  if (funds !== null) return refused(funds);
  const draft = context.draft;
  const fromBalance = balanceOfDraft(draft, order.from, order.resource) - order.amount;
  const toBalance = balanceOfDraft(draft, order.to, order.resource) + order.amount;
  setDraftBalance(draft, order.from, order.resource, fromBalance);
  setDraftBalance(draft, order.to, order.resource, toBalance);
  const entry = appendMove(
    context,
    order,
    { kind: "ACCOUNT", account: order.from },
    { kind: "ACCOUNT", account: order.to },
  );
  return applied([entry]);
}

function applyReserve(context: LedgerApplyContext, order: ReserveOrder): LedgerApplyResult {
  const failure =
    accountConflict(context.accounts, order.account) ??
    resourceConflict(context.resources, order.resource) ??
    sourceConflict(context.draft, order.account, order.resource, order.quantity);
  if (failure !== null) return refused(failure);
  const draft = context.draft;
  const reservation = takeReservationId(draft);
  draft.reservations.push({
    id: reservation,
    account: order.account,
    resource: order.resource,
    quantity: order.quantity,
    operationId: order.operationId,
  });
  return applied([], null, reservation);
}

function applyRelease(context: LedgerApplyContext, order: ReleaseOrder): LedgerApplyResult {
  const draft = context.draft;
  const index = draft.reservations.findIndex((entry) => entry.id === order.reservation);
  if (index === -1) {
    return refused({ code: "UNKNOWN_RESERVATION", reservation: order.reservation });
  }
  const reservation = draft.reservations[index];
  if (reservation === undefined) {
    return refused({ code: "UNKNOWN_RESERVATION", reservation: order.reservation });
  }
  if (order.quantity > reservation.quantity) {
    return refused({
      code: "EXCESS_RELEASE",
      reservation: order.reservation,
      required: order.quantity,
      available: reservation.quantity,
    });
  }
  if (order.quantity === reservation.quantity) {
    draft.reservations.splice(index, 1);
  } else {
    draft.reservations[index] = {
      ...reservation,
      quantity: reservation.quantity - order.quantity,
    };
  }
  return applied([], null, order.reservation);
}

function loanConflict(context: LedgerApplyContext, order: LoanOrder): LedgerConflict | null {
  const accounts =
    accountConflict(context.accounts, order.creditor) ??
    accountConflict(context.accounts, order.debtor);
  if (accounts !== null) return accounts;
  if (order.creditor === order.debtor) {
    return { code: "SELF_TRANSFER", account: order.creditor };
  }
  const resource = resourceConflict(context.resources, order.resource);
  if (resource !== null) return resource;
  if (ledgerResourceKind(context.resources, order.resource) !== "CURRENCY") {
    return { code: "RESOURCE_NOT_CURRENCY", resource: order.resource };
  }
  const deadline = contractDeadline(context.calendar, {
    id: order.fact,
    contractedAt: context.draft.instant,
    dueDate: order.dueDate,
  });
  if (!deadline.ok) return { code: "INVALID_DEADLINE", error: deadline.error };
  const duplicate = context.draft.obligations.find(
    (obligation) => obligation.deadline.id === order.fact,
  );
  if (duplicate !== undefined) {
    return { code: "DUPLICATE_DEADLINE", fact: order.fact, obligation: duplicate.id };
  }
  return (
    sourceConflict(context.draft, order.creditor, order.resource, order.amount) ??
    creditConflict(context.draft, order.debtor, order.resource, order.amount)
  );
}

function applyLoan(context: LedgerApplyContext, order: LoanOrder): LedgerApplyResult {
  const failure = loanConflict(context, order);
  if (failure !== null) return refused(failure);
  const draft = context.draft;
  const deadline = contractDeadline(context.calendar, {
    id: order.fact,
    contractedAt: draft.instant,
    dueDate: order.dueDate,
  });
  if (!deadline.ok) return refused({ code: "INVALID_DEADLINE", error: deadline.error });
  const creditorBalance = balanceOfDraft(draft, order.creditor, order.resource) - order.amount;
  const debtorBalance = balanceOfDraft(draft, order.debtor, order.resource) + order.amount;
  setDraftBalance(draft, order.creditor, order.resource, creditorBalance);
  setDraftBalance(draft, order.debtor, order.resource, debtorBalance);
  const obligation = takeObligationId(draft);
  draft.obligations.push({
    id: obligation,
    debtor: order.debtor,
    creditor: order.creditor,
    resource: order.resource,
    principal: order.amount,
    outstanding: order.amount,
    openedAt: draft.instant,
    deadline: deadline.value,
  });
  const entry = appendLedgerEntry(draft, {
    instant: draft.instant,
    operationId: order.operationId,
    line: 0,
    kind: "LOAN",
    resource: order.resource,
    amount: order.amount,
    from: { kind: "ACCOUNT", account: order.creditor },
    to: { kind: "ACCOUNT", account: order.debtor },
    obligation,
  });
  return applied([entry.id], obligation);
}

function paymentConflict(
  context: LedgerApplyContext,
  order: PaymentOrder,
  obligationIndex: number,
): LedgerConflict | null {
  const obligation = context.draft.obligations[obligationIndex];
  if (obligation === undefined) {
    return { code: "UNKNOWN_OBLIGATION", obligation: order.obligation };
  }
  if (obligation.outstanding === 0) {
    return { code: "OBLIGATION_SETTLED", obligation: order.obligation };
  }
  if (order.amount > obligation.outstanding) {
    return {
      code: "OVERPAYMENT",
      obligation: order.obligation,
      required: order.amount,
      available: obligation.outstanding,
    };
  }
  return (
    sourceConflict(context.draft, obligation.debtor, obligation.resource, order.amount) ??
    creditConflict(context.draft, obligation.creditor, obligation.resource, order.amount)
  );
}

function applyPayment(context: LedgerApplyContext, order: PaymentOrder): LedgerApplyResult {
  const draft = context.draft;
  const index = draft.obligations.findIndex((entry) => entry.id === order.obligation);
  if (index === -1) {
    return refused({ code: "UNKNOWN_OBLIGATION", obligation: order.obligation });
  }
  const failure = paymentConflict(context, order, index);
  if (failure !== null) return refused(failure);
  const obligation = draft.obligations[index];
  if (obligation === undefined) {
    return refused({ code: "UNKNOWN_OBLIGATION", obligation: order.obligation });
  }
  const debtorBalance =
    balanceOfDraft(draft, obligation.debtor, obligation.resource) - order.amount;
  const creditorBalance =
    balanceOfDraft(draft, obligation.creditor, obligation.resource) + order.amount;
  setDraftBalance(draft, obligation.debtor, obligation.resource, debtorBalance);
  setDraftBalance(draft, obligation.creditor, obligation.resource, creditorBalance);
  draft.obligations[index] = {
    ...obligation,
    outstanding: obligation.outstanding - order.amount,
  };
  const entry = appendLedgerEntry(draft, {
    instant: draft.instant,
    operationId: order.operationId,
    line: 0,
    kind: "PAYMENT",
    resource: obligation.resource,
    amount: order.amount,
    from: { kind: "ACCOUNT", account: obligation.debtor },
    to: { kind: "ACCOUNT", account: obligation.creditor },
    obligation: obligation.id,
  });
  return applied([entry.id], obligation.id);
}

/** Applies one normalized order to the draft through its kind-specific rule. */
export function applyLedgerOrder(
  context: LedgerApplyContext,
  order:
    | ProductionOrder
    | LossOrder
    | TransferOrder
    | ReserveOrder
    | ReleaseOrder
    | LoanOrder
    | PaymentOrder,
): LedgerApplyResult {
  switch (order.kind) {
    case "PRODUCTION":
      return applyProduction(context, order);
    case "LOSS":
      return applyLoss(context, order);
    case "TRANSFER":
      return applyTransfer(context, order);
    case "RESERVE":
      return applyReserve(context, order);
    case "RELEASE":
      return applyRelease(context, order);
    case "LOAN":
      return applyLoan(context, order);
    case "PAYMENT":
      return applyPayment(context, order);
  }
}
