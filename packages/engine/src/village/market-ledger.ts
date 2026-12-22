/** Reservation timeline and atomic two-leg settlement over a private LAR-04 draft. */
import type { Instant } from "./calendar.ts";
import { runLedgerOrders } from "./ledger-orders.ts";
import { freeBalanceOf } from "./ledger-query.ts";
import type { LedgerReceipt, ReleaseOrder, ReserveOrder, TransferOrder } from "./ledger-types.ts";
import { ownerOf } from "./market-admission.ts";
import type { Desk, Hold, MarketAuthorization, Proposal } from "./market-profile.ts";
import { TRANSACTION_INT_MAX, type OperationId } from "./transaction-types.ts";

type Posting =
  | Omit<ReserveOrder, "operationId">
  | Omit<ReleaseOrder, "operationId">
  | Omit<TransferOrder, "operationId">;

function post(desk: Desk, instant: Instant, line: Posting): LedgerReceipt | null {
  if (desk.nextOperation > TRANSACTION_INT_MAX) return null;
  const operationId = desk.nextOperation as OperationId;
  const result = runLedgerOrders(desk.ledger, { instant, orders: [{ ...line, operationId }] });
  if (!result.ok) return null;
  const receipt = result.value.issued[0];
  if (receipt?.status !== "APPLIED") return null;
  desk.ledger = result.value.ledger;
  desk.nextOperation++;
  return receipt;
}

function reserve(desk: Desk, order: Proposal): boolean {
  const buying = order.side === "BUY";
  const resource = buying ? desk.book.currency : desk.book.grain;
  const quantity = buying ? order.limit : desk.book.lotKg;
  const account = order.account;
  if (freeBalanceOf(desk.ledger, account, resource) < quantity) {
    desk.refused.push({ order: order.id, reason: buying ? "NO_FUNDS" : "NO_GRAIN" });
    return true;
  }
  const receipt = post(desk, order.submittedAt, { kind: "RESERVE", account, resource, quantity });
  if (!receipt || receipt.reservation === null) return false;
  desk.held.set(order.id, {
    order: order.id,
    reservation: receipt.reservation,
    resource,
    quantity,
    reserve: receipt.operationId,
  });
  return true;
}

function release(desk: Desk, hold: Hold, releasedAt: Instant): boolean {
  const { reservation, quantity } = hold;
  const receipt = post(desk, releasedAt, { kind: "RELEASE", reservation, quantity });
  if (!receipt) return false;
  desk.held.delete(hold.order);
  desk.reservations.push({ ...hold, release: receipt.operationId, releasedAt });
  return true;
}

function expire(desk: Desk, order: Proposal): boolean {
  const hold = desk.held.get(order.id);
  if (!hold) return true;
  desk.refused.push({ order: order.id, reason: "EXPIRED" });
  return release(desk, hold, order.until);
}

/** Process expirations before requests at the same instant. No expired hold reaches pricing. */
export function admit(desk: Desk, orders: readonly Proposal[]): boolean {
  const timeline = [];
  for (const order of orders) {
    timeline.push({ at: order.submittedAt, start: 1, order });
    if (order.until <= desk.book.at) timeline.push({ at: order.until, start: 0, order });
  }
  timeline.sort((a, b) => a.at - b.at || a.start - b.start || a.order.id - b.order.id);
  for (const step of timeline) {
    const ok = step.start === 1 ? reserve(desk, step.order) : expire(desk, step.order);
    if (!ok) return false;
  }
  return true;
}

function settle(desk: Desk, pair: MarketAuthorization, buyer: Proposal): boolean {
  const lot = desk.lots.get(pair.lot);
  const holder = ownerOf(desk, buyer.account);
  if (!lot || !holder) return false;
  const { at, grain, currency } = desk.book;
  const goods = post(desk, at, {
    kind: "TRANSFER",
    from: lot.account,
    to: buyer.account,
    resource: grain,
    amount: lot.amount,
  });
  if (!goods) return false;
  const money = post(desk, at, {
    kind: "TRANSFER",
    from: buyer.account,
    to: lot.account,
    resource: currency,
    amount: pair.price,
  });
  if (!money) return false;
  desk.lots.set(lot.id, { ...lot, account: buyer.account, holder });
  desk.trades.push({
    ...pair,
    grainOperation: goods.operationId,
    currencyOperation: money.operationId,
  });
  return true;
}

/** Publish only after all releases, both transfers of every pair and the final clock advance. */
export function settleAll(desk: Desk, pairs: readonly MarketAuthorization[]): boolean {
  const used = new Set(pairs.flatMap((pair) => [pair.seller, pair.buyer]));
  for (const hold of [...desk.held.values()].sort((a, b) => a.order - b.order)) {
    if (!used.has(hold.order)) desk.refused.push({ order: hold.order, reason: "UNMATCHED" });
    if (!release(desk, hold, desk.book.at)) return false;
  }
  const orders = new Map(desk.book.orders.map((row) => [row.id, row]));
  for (const pair of pairs) {
    const buyer = orders.get(pair.buyer);
    if (!buyer || !settle(desk, pair, buyer)) return false;
  }
  const final = runLedgerOrders(desk.ledger, { instant: desk.book.at });
  if (!final.ok) return false;
  desk.ledger = final.value.ledger;
  return true;
}
