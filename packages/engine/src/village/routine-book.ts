/** Settlement of performed work and personal expenses over LAR-04 (ADR 0049). */
import { err, ok, type Result } from "../domain/result.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import { runLedgerOrders } from "./ledger-orders.ts";
import { balanceOf, reservedOf } from "./ledger-query.ts";
import type { VillageLedger } from "./ledger-types.ts";
import type { RoutineDay, RoutineOffer, RoutinePending } from "./routine-schema.ts";
import type {
  RoutineDecision,
  RoutineError,
  RoutineMoney,
  RoutineRefusal,
} from "./routine-types.ts";

/** A speculative ledger never mutates the opening book or earlier choices. */
export interface RoutineBook {
  readonly opening: VillageLedger;
  readonly ledger: VillageLedger;
  readonly transfers: readonly RoutinePending[];
  readonly pending: readonly RoutinePending[];
}

/** Complete terms shared by the decision record and its settlement. */
export function paymentFor(
  day: RoutineDay,
  offer: RoutineOffer,
  payment: NonNullable<RoutineOffer["payment"]>,
): RoutinePending {
  const work = offer.activity === "WORK";
  return {
    at: payment.at ?? offer.until,
    eventId: offer.eventId,
    order: {
      kind: "TRANSFER",
      operationId: payment.operationId,
      from: work ? payment.counterparty : day.account,
      to: work ? day.account : payment.counterparty,
      resource: day.currency,
      amount: payment.amount,
    },
  };
}

function fundsAtStart(
  book: RoutineBook,
  day: RoutineDay,
  from: Instant,
  expense: number,
): RoutineRefusal | null {
  let balance = balanceOf(book.opening, day.account, day.currency);
  for (const { at, order } of book.transfers) {
    if (at > from) break;
    balance += order.to === day.account ? order.amount : -order.amount;
  }
  if (expense > balance) return "INSUFFICIENT_BALANCE";
  const free = balance - reservedOf(book.opening, day.account, day.currency);
  return expense > free ? "INSUFFICIENT_FREE" : null;
}

function apply(
  ledger: VillageLedger,
  transfer: RoutinePending,
): Result<VillageLedger, RoutineRefusal> {
  const batch = runLedgerOrders(ledger, { instant: transfer.at, orders: [transfer.order] });
  if (!batch.ok) return err(batch.error.code);
  const receipt = batch.value.issued[0];
  if (receipt?.status !== "APPLIED") return err(receipt?.conflict?.code ?? "OPERATION_CONFLICT");
  return ok(batch.value.ledger);
}

// Check all commitments but publish only settlements before the next midnight.
// The caller can collect a debt on the final second after these transfers.
function settle(
  opening: VillageLedger,
  rows: readonly RoutinePending[],
  midnight: number,
): Result<RoutineBook, RoutineRefusal> {
  const transfers = [...rows].sort(
    (a, b) => a.at - b.at || a.order.operationId - b.order.operationId,
  );
  let preview = opening;
  let ledger = opening;
  const pending: RoutinePending[] = [];
  for (const row of transfers) {
    const result = apply(preview, row);
    if (!result.ok) return result;
    preview = result.value;
    if (row.at === midnight) pending.push(row);
    else ledger = preview;
  }
  return ok({ opening, ledger, transfers, pending });
}

/** The previous day's midnight orders are settled before today's choices. */
export function openRoutineBook(
  ledger: VillageLedger,
  day: RoutineDay & { readonly pending: readonly RoutinePending[] },
): Result<RoutineBook, RoutineError> {
  const opening = settle(ledger, day.pending, (day.day + 1) * SECONDS_PER_DAY);
  return opening.ok ? opening : err({ code: "INVALID_PENDING" });
}

/**
 * Previews all accepted transfers in effective order. A deferred wage can
 * settle after another expense. That expense must already be affordable when
 * the activity begins, and every earlier commitment must still settle.
 */
export function tryRoutinePayment(
  book: RoutineBook,
  day: RoutineDay,
  offer: RoutineOffer,
): Result<RoutineBook, RoutineRefusal> {
  const payment = offer.payment;
  if (payment === undefined) return ok(book);
  if (offer.activity !== "WORK") {
    const failure = fundsAtStart(book, day, offer.from, payment.amount);
    if (failure !== null) return err(failure);
  }
  const transfers = [...book.transfers, paymentFor(day, offer, payment)];
  return settle(book.opening, transfers, (day.day + 1) * SECONDS_PER_DAY);
}

/** Accrual follows the work, while income and expenses follow actual cash. */
export function dayMoney(
  book: RoutineBook,
  day: RoutineDay,
  journal: readonly RoutineDecision[],
): RoutineMoney {
  const midnight = (day.day + 1) * SECONDS_PER_DAY;
  const accrued = journal.reduce((sum, row) => sum + Math.max(0, row.chosen.net), 0);
  let income = 0;
  let expenses = 0;
  for (const { at, order } of book.transfers) {
    if (at === midnight) continue;
    if (order.to === day.account) income += order.amount;
    else expenses += order.amount;
  }
  return {
    opening: balanceOf(book.opening, day.account, day.currency),
    accrued,
    income,
    expenses,
    closing: balanceOf(book.ledger, day.account, day.currency),
  };
}
