/**
 * Synthetic states, operations and unwrap helpers for the village
 * transactions tests (TEM-04). Every value is synthetic; no clock, randomness,
 * network or model is used.
 */
import type { Result } from "../../src/domain/result.ts";
import { drawAddress, drawVillage, type DrawKey } from "../../src/village/draws.ts";
import {
  TRANSACTION_TIE_BREAK_CAUSE,
  TRANSACTION_TIE_BREAK_PURPOSE,
  createTransactionState,
  runTransaction,
  type AccountId,
  type EffectId,
  type OperationId,
  type ResourceId,
  type TransactionBalance,
  type TransactionContract,
  type TransactionError,
  type TransactionInput,
  type TransactionIntention,
  type TransactionLine,
  type TransactionOutcome,
  type TransactionReceipt,
  type TransactionReservation,
  type TransactionResource,
  type TransactionShock,
  type TransactionState,
} from "../../src/village/transactions.ts";
import { instant } from "./village.ts";

/** Campaign draw key used by the transaction fixtures. */
export const TEST_DRAW_KEY: DrawKey = { low: 1, high: 2 };

/** Fixture constructors; the brand is earned by the validated small integer. */
export function operationId(value: number): OperationId {
  return value as OperationId;
}

export function accountId(value: number): AccountId {
  return value as AccountId;
}

export function resourceId(value: number): ResourceId {
  return value as ResourceId;
}

export function effectId(value: number): EffectId {
  return value as EffectId;
}

/** Unwraps a successful result in test support; a failure is a broken fixture. */
export function value<T, E>(result: Result<T, E>): T {
  if (!result.ok) throw new Error(String(result.error));
  return result.value;
}

/** Unwraps an expected failure in test support; a success is a broken fixture. */
export function error<T, E>(result: Result<T, E>): E {
  if (result.ok) throw new Error("expected a failure");
  return result.error;
}

export function resource(id: number, capacity: number): TransactionResource {
  return { resource: resourceId(id), capacity };
}

export function balance(account: number, amount: number): TransactionBalance {
  return { account: accountId(account), amount };
}

export function reserveLine(
  resourceNumber: number,
  holder: number,
  quantity: number,
  start: number,
  end: number,
): TransactionLine {
  return {
    kind: "RESERVE",
    resource: resourceId(resourceNumber),
    holder: accountId(holder),
    quantity,
    start: instant(start),
    end: instant(end),
  };
}

export function transferLine(from: number, to: number, amount: number): TransactionLine {
  return { kind: "TRANSFER", from: accountId(from), to: accountId(to), amount };
}

export interface IntentionOptions {
  readonly operationId: number;
  readonly lines: readonly TransactionLine[];
  readonly right?: number;
  readonly urgency?: number;
  readonly deadline?: number | null;
  readonly waiting?: number;
  readonly cause?: number | null;
}

export function intention(options: IntentionOptions): TransactionIntention {
  const cause =
    options.cause === undefined || options.cause === null ? null : effectId(options.cause);
  const deadline =
    options.deadline === undefined || options.deadline === null ? null : instant(options.deadline);
  return {
    operationId: operationId(options.operationId),
    right: options.right ?? 1,
    urgency: options.urgency ?? 1,
    deadline,
    waiting: options.waiting ?? 0,
    cause,
    lines: options.lines,
  };
}

export function shock(
  opId: number,
  account: number,
  delta: number,
  cause: number | null = null,
): TransactionShock {
  return {
    operationId: operationId(opId),
    account: accountId(account),
    delta,
    cause: cause === null ? null : effectId(cause),
  };
}

export function contract(
  opId: number,
  debtor: number,
  creditor: number,
  amount: number,
  cause: number | null = null,
): TransactionContract {
  return {
    operationId: operationId(opId),
    debtor: accountId(debtor),
    creditor: accountId(creditor),
    amount,
    cause: cause === null ? null : effectId(cause),
  };
}

export interface StateOptions {
  readonly instant?: number;
  readonly balances?: readonly TransactionBalance[];
  readonly resources?: readonly TransactionResource[];
  readonly drawKey?: DrawKey;
}

export function transactionState(options: StateOptions = {}): TransactionState {
  return value(
    createTransactionState({
      instant: instant(options.instant ?? 0),
      drawKey: options.drawKey ?? TEST_DRAW_KEY,
      balances: options.balances ?? [],
      resources: options.resources ?? [],
    }),
  );
}

export function runTransactionOk(
  state: TransactionState,
  input: TransactionInput,
): TransactionOutcome {
  return value(runTransaction(state, input));
}

export function runTransactionError(
  state: TransactionState,
  input: TransactionInput,
): TransactionError {
  return error(runTransaction(state, input));
}

/** The first receipt of an operation in the canonical receipt list. */
export function receiptOf(state: TransactionState, opId: number): TransactionReceipt | undefined {
  return state.receipts.find((receipt) => receipt.operationId === operationId(opId));
}

export function balanceOf(state: TransactionState, account: number): number {
  return state.balances.find((entry) => entry.account === accountId(account))?.amount ?? 0;
}

/** The active reservation of a resource held by a given holder, if any. */
export function reservationOf(
  state: TransactionState,
  holder: number,
): TransactionReservation | undefined {
  return state.reservations.find((reservation) => reservation.holder === accountId(holder));
}

/** The holder of the active reservation of a resource, or null when it is free. */
export function holderOn(state: TransactionState, resourceNumber: number): number | null {
  const found = state.reservations.find(
    (reservation) => reservation.resource === resourceId(resourceNumber),
  );
  return found === undefined ? null : found.holder;
}

function tieBreakAddress(anchor: number, atSeconds: number) {
  return drawAddress({
    domain: "TIE_BREAK",
    purpose: TRANSACTION_TIE_BREAK_PURPOSE,
    entity: anchor,
    instant: atSeconds,
    cause: TRANSACTION_TIE_BREAK_CAUSE,
    position: 0,
  });
}

/** The draw outcome for a tied pair, reproduced independently of the reducer. */
export function tieBreakFirst<T>(
  key: DrawKey,
  anchor: number,
  atSeconds: number,
  first: T,
  second: T,
): T {
  const drawn = value(
    drawVillage(key, tieBreakAddress(anchor, atSeconds), { kind: "UNIFORM", bound: 2 }),
  );
  return drawn.outcome === 0 ? first : second;
}

/** The winning and losing members of a tied pair, in draw order. */
export function tieBreakOrder<T>(
  key: DrawKey,
  anchor: number,
  atSeconds: number,
  first: T,
  second: T,
): readonly [T, T] {
  const winner = tieBreakFirst(key, anchor, atSeconds, first, second);
  return winner === first ? [first, second] : [second, first];
}
