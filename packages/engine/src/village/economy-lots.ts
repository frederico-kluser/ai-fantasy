/** Partition, combine and move whole units with explicit provenance (ECO-01). */
import type { Instant } from "./calendar.ts";
import { owner } from "./economy-opening.ts";
import type { EventOf } from "./economy-schema.ts";
import type { EconomyLot, Failure, Inventory, LotPortion } from "./economy-types.ts";
import { runLedgerOrders } from "./ledger-orders.ts";
import type { LossOrder, TransferOrder } from "./ledger-types.ts";
import { TRANSACTION_INT_MAX } from "./transaction-types.ts";

/** Consume roots in canonical order, preserving a positive remainder per surviving root. */
export function take(lot: EconomyLot, amount: number) {
  const taken: LotPortion[] = [];
  const rest: LotPortion[] = [];
  let needed = amount;
  for (const portion of lot.origins) {
    const part = Math.min(needed, portion.amount);
    if (part > 0) taken.push({ root: portion.root, amount: part });
    if (part < portion.amount) rest.push({ root: portion.root, amount: portion.amount - part });
    needed -= part;
  }
  return { taken, rest };
}

// A partial debit preserves the availability of the units left in the original lot.
function replaceLot(state: Inventory, lot: EconomyLot, at: Instant | null): void {
  if (lot.amount === 0) state.lots.delete(lot.id);
  else state.lots.set(lot.id, lot);
  if (at !== null) state.availableFrom.set(lot.id, at);
}

export function splitLot(state: Inventory, event: EventOf<"SPLIT">): Failure {
  const source = state.lots.get(event.lot);
  if (!source) return "UNKNOWN_REFERENCE";
  if (state.availableFrom.has(event.child)) return "DUPLICATE_ASSET";
  if (event.amount >= source.amount) return "INVALID_AMOUNT";
  const { taken, rest } = take(source, event.amount);
  replaceLot(state, { ...source, amount: source.amount - event.amount, origins: rest }, null);
  replaceLot(state, { ...source, id: event.child, amount: event.amount, origins: taken }, event.at);
  return null;
}

function compatible(a: EconomyLot, b: EconomyLot): boolean {
  return (
    a.id !== b.id &&
    a.resource === b.resource &&
    a.account === b.account &&
    a.place === b.place &&
    a.quality === b.quality &&
    a.condition === b.condition &&
    a.author === b.author &&
    a.until === b.until
  );
}

function combine(a: EconomyLot, b: EconomyLot): LotPortion[] {
  const byRoot = new Map<number, number>();
  for (const { root, amount } of [...a.origins, ...b.origins]) {
    byRoot.set(root, (byRoot.get(root) ?? 0) + amount);
  }
  return [...byRoot].map(([root, amount]) => ({ root, amount })).sort((x, y) => x.root - y.root);
}

export function mergeLots(state: Inventory, event: EventOf<"MERGE">): Failure {
  const source = state.lots.get(event.source);
  const target = state.lots.get(event.target);
  if (!source || !target) return "UNKNOWN_REFERENCE";
  if (!compatible(source, target)) return "INCOMPATIBLE_LOTS";
  const amount = source.amount + target.amount;
  if (amount > TRANSACTION_INT_MAX) return "INVALID_AMOUNT";
  state.lots.delete(source.id);
  replaceLot(state, { ...target, amount, origins: combine(source, target) }, event.at);
  return null;
}

/** A replayed receipt never removes material a second time. */
function post(state: Inventory, instant: Instant, order: LossOrder | TransferOrder): boolean {
  const result = runLedgerOrders(state.ledger, { instant, orders: [order] });
  if (!result.ok || result.value.issued[0]?.status !== "APPLIED") return false;
  state.ledger = result.value.ledger;
  return true;
}

export function debitLot(state: Inventory, event: EventOf<"LOSS" | "REPAIR">): Failure {
  const source = state.lots.get(event.lot);
  if (!source) return "UNKNOWN_REFERENCE";
  const amount = event.kind === "LOSS" ? event.amount : 1;
  if (amount > source.amount) return "INVALID_AMOUNT";
  const { operationId, fact } = event;
  const { account, resource } = source;
  if (!post(state, event.at, { kind: "LOSS", operationId, account, resource, amount }))
    return "LEDGER_REFUSED";
  const { taken, rest } = take(source, amount);
  replaceLot(state, { ...source, amount: source.amount - amount, origins: rest }, null);
  state.losses.push({ lot: source.id, cause: event.kind, fact, operationId, origins: taken });
  return null;
}

export function authorizeLot(state: Inventory, grant: EventOf<"AUTHORIZE_LOT">): Failure {
  const lot = state.lots.get(grant.lot);
  if (!lot || !owner(state, grant.to)) return "UNKNOWN_REFERENCE";
  if (lot.account !== grant.from || grant.to === grant.from) return "INVALID_AUTHORIZATION";
  state.grants.set(grant.fact, { grant, lot });
  return null;
}

export function deliverLot(
  state: Inventory,
  grant: EventOf<"AUTHORIZE_LOT">,
  snapshot: EconomyLot | undefined,
  at: Instant,
): Failure {
  const lot = state.lots.get(grant.lot);
  // Lots are replaced, never edited. Even a split followed by reunion invalidates this permit.
  if (!lot || lot !== snapshot) return "STALE_AUTHORIZATION";
  const { operationId, from, to } = grant;
  const holder = owner(state, to);
  if (!holder) return "UNKNOWN_REFERENCE";
  const order: TransferOrder = {
    kind: "TRANSFER",
    operationId,
    from,
    to,
    resource: lot.resource,
    amount: lot.amount,
  };
  if (!post(state, at, order)) return "LEDGER_REFUSED";
  replaceLot(state, { ...lot, account: to, holder }, at);
  return null;
}
