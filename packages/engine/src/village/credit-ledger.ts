/** LAR-04 owns the one bilateral balance. Nominal entries never move a unit of cash. */
import { allocationHash, loanIdentity } from "./ledger-check-receipts.ts";
import { dateOfInstant, type Instant } from "./calendar.ts";
import type { Action, Draft, Installment, VillageCreditContext } from "./credit-schema.ts";
import { proveVillageLoan } from "./exchange-loan.ts";
import { appendLedgerEntry, draftFromLedger, ledgerFromDraft } from "./ledger-draft.ts";
import { postContractPayment, runLedgerOrders } from "./ledger-orders.ts";
import { balanceOf } from "./ledger-query.ts";
import type { LedgerEntry, LedgerOrder, LedgerObligation } from "./ledger-types.ts";
import { type OperationId, TRANSACTION_INT_MAX } from "./transaction-types.ts";

function post(draft: Draft, instant: Instant, order: LedgerOrder) {
  const result =
    order.kind === "PAYMENT"
      ? postContractPayment(draft.ledger, instant, order)
      : runLedgerOrders(draft.ledger, { instant, orders: [order] });
  if (!result.ok) return null;
  const receipt = result.value.issued[0];
  if (!receipt || receipt.status === "CONFLICT") return null;
  draft.ledger = result.value.ledger;
  return receipt;
}

function pledge(draft: Draft, instant: Instant) {
  const { guarantee, debtor } = draft.offer.terms;
  if (!guarantee) return true;
  const { resource, quantity, reserve: operationId } = guarantee;
  const receipt = post(draft, instant, {
    kind: "RESERVE",
    operationId,
    resource,
    quantity,
    account: debtor.account,
  });
  if (receipt?.status !== "APPLIED" || receipt.reservation === null) return false;
  draft.guarantee = receipt.reservation;
  return true;
}

export function release(draft: Draft, instant: Instant) {
  const { guarantee } = draft.offer.terms;
  const reservation = draft.guarantee;
  if (!guarantee || reservation === null) return true;
  const { release: operationId, quantity } = guarantee;
  const receipt = post(draft, instant, { kind: "RELEASE", operationId, reservation, quantity });
  if (receipt?.status !== "APPLIED") return false;
  draft.guarantee = null;
  return true;
}

function protect(draft: Draft) {
  const guarantee = draft.ledger.reservations.find((row) => row.id === draft.guarantee) ?? null;
  const installments = draft.offer.terms.installments.map(({ id, amount, charge }) => ({
    id,
    amount,
    charge,
  }));
  const credit = { seal: draft.offer.seal, guarantee, installments };
  const debt = draft.ledger.obligations[draft.proof?.obligation ?? -1];
  if (!debt) return false;
  const protectedDebt = { ...debt, credit };
  const obligations = draft.ledger.obligations.map((row) =>
    row.id === debt.id ? protectedDebt : row,
  );
  const receipts = draft.ledger.receipts.map((row) =>
    row.kind === "LOAN" && row.obligation === debt.id
      ? { ...row, contentHash: loanIdentity(protectedDebt) }
      : row,
  );
  draft.ledger = { ...draft.ledger, obligations, receipts };
  return true;
}

export function fund(ctx: VillageCreditContext, draft: Draft, event: Action) {
  const { id: operationId, at } = event;
  const { currency, principal, creditor, debtor, due, fact, installments } = draft.offer.terms;
  const date = dateOfInstant(draft.ledger.calendar, due);
  if (!date.ok || !pledge(draft, at)) return false;
  const receipt = post(draft, at, {
    kind: "LOAN",
    operationId,
    creditor: creditor.account,
    debtor: debtor.account,
    resource: currency,
    amount: principal,
    fact,
    dueDate: date.value,
  });
  if (receipt?.status !== "APPLIED") return false;
  const proof = proveVillageLoan({ ...ctx, ledger: draft.ledger }, { operationId, at });
  if (!proof.ok) return false;
  draft.proof = proof.value;
  if (!protect(draft)) return false;
  for (const base of installments) {
    const terms = {
      ...base,
      revision: 1,
      charged: 0,
      chargeBalance: 0,
      paid: 0,
      forgiven: 0,
      outstanding: base.amount,
    };
    draft.installments.push(terms);
    draft.versions.push({ operation: operationId, previous: null, at, terms });
  }
  return true;
}

export function pay(draft: Draft, event: Extract<Action, { kind: "PAY" }>, item: Installment) {
  if (!draft.proof) return null;
  const { obligation } = draft.proof;
  const receipt = post(draft, event.at, {
    kind: "PAYMENT",
    operationId: event.id,
    obligation,
    amount: event.amount,
  });
  if (receipt?.status !== "APPLIED") return receipt?.status ?? null;
  const work = draftFromLedger(draft.ledger);
  const line = work.entries[receipt.entries[0] ?? -1];
  if (!line) return null;
  const allocation = { installment: item.id, charges: Math.min(event.amount, item.chargeBalance) };
  const allocated = { ...line, allocation };
  work.entries[line.id] = allocated;
  work.receipts[work.receipts.indexOf(receipt)] = {
    ...receipt,
    contentHash: allocationHash(allocated),
  };
  draft.ledger = ledgerFromDraft(draft.ledger, work);
  return receipt.status;
}

function adjustmentReceipt(
  line: LedgerEntry & { operationId: OperationId; kind: "CHARGE" | "FORGIVENESS" },
) {
  const { kind, obligation, instant, operationId } = line;
  const contentHash = allocationHash(line);
  return {
    operationId,
    kind,
    instant,
    contentHash,
    status: "APPLIED" as const,
    entries: [line.id],
    obligation,
    reservation: null,
    conflict: null,
  };
}

function nominalParties(debt: LedgerObligation, charge: boolean) {
  const { creditor, debtor } = debt;
  const from = { kind: "ACCOUNT", account: charge ? debtor : creditor } as const;
  const to = { kind: "ACCOUNT", account: charge ? creditor : debtor } as const;
  return { from, to };
}

/** Only an approved credit event can append a noncash claim or its bilateral cancellation. */
export function nominal(
  draft: Draft,
  event: Action,
  kind: "CHARGE" | "FORGIVENESS",
  amount: number,
  item: Installment,
) {
  if (!draft.proof || draft.ledger.nextEntry >= TRANSACTION_INT_MAX) return false;
  const { obligation, resource } = draft.proof;
  const work = draftFromLedger(draft.ledger);
  const debt = work.obligations[obligation];
  if (!debt || debt.outstanding === 0) return false;
  const charge = kind === "CHARGE";
  const outstanding = debt.outstanding + (charge ? amount : -amount);
  if (!Number.isSafeInteger(outstanding) || outstanding < 0) return false;
  const { id: operationId, at: instant } = event;
  work.instant = instant;
  work.obligations[obligation] = { ...debt, outstanding };

  const line = appendLedgerEntry(work, {
    kind,
    instant,
    operationId,
    line: 0,
    allocation: {
      installment: item.id,
      charges: charge ? amount : Math.min(item.chargeBalance, amount),
    },
    amount,
    ...nominalParties(debt, charge),
    resource,
    obligation,
  });
  work.receipts.push(adjustmentReceipt({ ...line, kind, operationId }));
  draft.ledger = ledgerFromDraft(draft.ledger, work);
  return true;
}

/** Paired account and obligation snapshots, excluding unrelated assets and other loans. */
export function position(draft: Draft) {
  const { creditor, debtor, currency } = draft.offer.terms;
  const creditorCash = balanceOf(draft.ledger, creditor.account, currency);
  const debtorCash = balanceOf(draft.ledger, debtor.account, currency);
  const debt = draft.proof ? draft.ledger.obligations[draft.proof.obligation]?.outstanding : 0;
  const right = draft.installments.reduce((sum, item) => sum + item.outstanding, 0);
  if (debt !== right || !Number.isSafeInteger(creditorCash + right)) return null;
  return {
    creditorCash,
    debtorCash,
    right,
    debt,
    creditorNet: creditorCash + right,
    debtorNet: debtorCash - debt,
  };
}
