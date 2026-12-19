/**
 * Deterministic phase steps of the village transaction reducer: released
 * intervals, mandatory shocks, valid contracts and overdue assessment
 * (village.md §3.4, ADR 0037, TEM-04). Each step changes the private draft;
 * an accounting failure returns its diagnostic so the caller discards it.
 */
import type { Instant } from "./calendar.ts";
import {
  addReceipt,
  balanceOfDraft,
  chainCauses,
  emitBalanceEffect,
  emitOverdueEffect,
  emitReleaseEffect,
  setDraftBalance,
  transactionFailure,
  type NormalizedContract,
  type NormalizedShock,
  type ReservationEffectFields,
  type TransactionWork,
} from "./transaction-core.ts";
import type { EffectId, TransactionError, TransactionReservation } from "./transaction-types.ts";

function reservationEffectFields(reservation: TransactionReservation): ReservationEffectFields {
  return {
    resource: reservation.resource,
    holder: reservation.holder,
    quantity: reservation.quantity,
    start: reservation.start,
    end: reservation.end,
    reservation: reservation.id,
  };
}

/**
 * CLOSE_INTERVALS: releases reservations whose end is at or before the
 * transaction instant and records one RELEASE effect caused by the reservation.
 */
export function releaseFinishedIntervals(work: TransactionWork): void {
  const active: TransactionReservation[] = [];
  for (const reservation of work.draft.reservations) {
    if (reservation.end > work.draft.instant) {
      active.push(reservation);
      continue;
    }
    emitReleaseEffect(
      work.draft,
      {
        phase: "CLOSE_INTERVALS",
        operationId: null,
        line: null,
        causes: [reservation.createdBy],
      },
      reservationEffectFields(reservation),
    );
  }
  work.draft.reservations = active;
}

function shockError(
  entry: NormalizedShock,
  available: number,
  next: number,
  instant: Instant,
): TransactionError | null {
  if (!Number.isSafeInteger(next)) {
    return transactionFailure("AMOUNT_OVERFLOW", {
      phase: "APPLY_SHOCKS",
      operationId: entry.operationId,
      account: entry.account,
      required: entry.delta,
      available,
      instant,
    });
  }
  if (next < 0) {
    return transactionFailure("NEGATIVE_BALANCE", {
      phase: "APPLY_SHOCKS",
      operationId: entry.operationId,
      account: entry.account,
      required: -entry.delta,
      available,
      instant,
    });
  }
  return null;
}

function applyOneShock(work: TransactionWork, entry: NormalizedShock): TransactionError | null {
  const draft = work.draft;
  const available = balanceOfDraft(draft, entry.account);
  const next = available + entry.delta;
  const invalid = shockError(entry, available, next, draft.instant);
  if (invalid !== null) return invalid;
  const effect = emitBalanceEffect(
    draft,
    {
      phase: "APPLY_SHOCKS",
      operationId: entry.operationId,
      line: null,
      causes: chainCauses(null, entry.cause),
    },
    entry.account,
    entry.delta,
  );
  setDraftBalance(draft, entry.account, next);
  addReceipt(work, {
    operationId: entry.operationId,
    contentHash: entry.contentHash,
    kind: "SHOCK",
    status: "APPLIED",
    instant: draft.instant,
    effects: [effect.id],
    conflict: null,
  });
  return null;
}

/**
 * APPLY_SHOCKS: every shock is mandatory. A negative balance or an unsafe sum
 * aborts the whole transaction.
 */
export function applyShocks(
  work: TransactionWork,
  shocks: readonly NormalizedShock[],
): TransactionError | null {
  for (const entry of shocks) {
    const error = applyOneShock(work, entry);
    if (error !== null) return error;
  }
  return null;
}

/** Result of the contract phase: contracts still unpaid after all attempts. */
export interface ContractSettlement {
  readonly overdue: readonly NormalizedContract[];
  readonly error: TransactionError | null;
}

interface ContractAttempt {
  readonly settled: boolean;
  readonly error: TransactionError | null;
}

function contractOverflow(
  entry: NormalizedContract,
  credit: number,
  instant: Instant,
): TransactionError {
  return transactionFailure("AMOUNT_OVERFLOW", {
    phase: "SETTLE_TRANSFERS",
    operationId: entry.operationId,
    account: entry.creditor,
    required: entry.amount,
    available: credit,
    instant,
  });
}

function settleTransfer(
  work: TransactionWork,
  entry: NormalizedContract,
  available: number,
  creditNext: number,
): void {
  const draft = work.draft;
  const debit = emitBalanceEffect(
    draft,
    {
      phase: "SETTLE_TRANSFERS",
      operationId: entry.operationId,
      line: null,
      causes: chainCauses(null, entry.cause),
    },
    entry.debtor,
    -entry.amount,
  );
  setDraftBalance(draft, entry.debtor, available - entry.amount);
  const credit = emitBalanceEffect(
    draft,
    {
      phase: "SETTLE_TRANSFERS",
      operationId: entry.operationId,
      line: null,
      causes: chainCauses(debit.id, null),
    },
    entry.creditor,
    entry.amount,
  );
  setDraftBalance(draft, entry.creditor, creditNext);
  addContractReceipt(work, entry, [debit.id, credit.id]);
}

function addContractReceipt(
  work: TransactionWork,
  entry: NormalizedContract,
  effects: readonly EffectId[],
): void {
  addReceipt(work, {
    operationId: entry.operationId,
    contentHash: entry.contentHash,
    kind: "CONTRACT",
    status: "APPLIED",
    instant: work.draft.instant,
    effects,
    conflict: null,
  });
}

function settleContract(work: TransactionWork, entry: NormalizedContract): ContractAttempt {
  const available = balanceOfDraft(work.draft, entry.debtor);
  if (available < entry.amount) return { settled: false, error: null };
  const credit = balanceOfDraft(work.draft, entry.creditor);
  const creditNext = credit + entry.amount;
  if (!Number.isSafeInteger(creditNext)) {
    return {
      settled: false,
      error: contractOverflow(entry, credit, work.draft.instant),
    };
  }
  settleTransfer(work, entry, available, creditNext);
  return { settled: true, error: null };
}

/** SETTLE_TRANSFERS: settles every valid contract whose debtor can pay it. */
export function settleContracts(
  work: TransactionWork,
  contracts: readonly NormalizedContract[],
): ContractSettlement {
  const overdue: NormalizedContract[] = [];
  for (const entry of contracts) {
    const attempt = settleContract(work, entry);
    if (attempt.error !== null) return { overdue, error: attempt.error };
    if (!attempt.settled) overdue.push(entry);
  }
  return { overdue, error: null };
}

function recordOverdue(work: TransactionWork, entry: NormalizedContract): void {
  const effect = emitOverdueEffect(
    work.draft,
    {
      phase: "ASSESS_OVERDUE",
      operationId: entry.operationId,
      line: null,
      causes: chainCauses(null, entry.cause),
    },
    entry.debtor,
    entry.creditor,
    entry.amount,
  );
  addReceipt(work, {
    operationId: entry.operationId,
    contentHash: entry.contentHash,
    kind: "CONTRACT",
    status: "OVERDUE",
    instant: work.draft.instant,
    effects: [effect.id],
    conflict: null,
  });
}

/** ASSESS_OVERDUE: records one OVERDUE effect and receipt for each unpaid contract. */
export function assessOverdue(work: TransactionWork, overdue: readonly NormalizedContract[]): void {
  for (const entry of overdue) recordOverdue(work, entry);
}
