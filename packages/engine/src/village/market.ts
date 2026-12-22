/** Local grain markets with explicit reservation, authorization and settlement (ADR 0063). */
import { err, ok } from "../domain/result.ts";
import { canonicalize } from "../session/canonical.ts";
import { reconciled } from "./economy-opening.ts";
import { checkVillageFoundation } from "./foundation-check.ts";
import { placeExists } from "./foundation-shared.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { ResidentId } from "./ids.ts";
import { checkVillageLedger } from "./ledger-check.ts";
import { applicants, localAccess, ownerOf } from "./market-admission.ts";
import { admit, settleAll } from "./market-ledger.ts";
import { authorize } from "./market-pricing.ts";
import {
  marketSchema,
  type Book,
  type Desk,
  type MarketMethod,
  type MarketResult,
  type VillageMarket,
  type VillageMarketContext,
} from "./market-profile.ts";

export type {
  MarketAuthorization,
  MarketError,
  MarketMethod,
  MarketRefusal,
  MarketReservation,
  MarketTrade,
  VillageMarket,
  VillageMarketContext,
  VillageMarketRequest,
} from "./market-profile.ts";

function validStock(desk: Desk): boolean {
  if (!reconciled(desk) || !checkVillageLedger(desk.ledger).ok) return false;
  for (const lot of desk.lots.values()) {
    const holder = ownerOf(desk, lot.account);
    if (!holder || canonicalize(lot.holder) !== canonicalize(holder)) return false;
    const total = lot.origins.reduce((n, part) => n + part.amount, 0);
    if (total !== lot.amount) return false;
  }
  return true;
}

function validMarket(ctx: VillageMarketContext, book: Book): boolean {
  const { foundation, stock } = ctx;
  const { ledger } = stock;
  if (!checkVillageFoundation(foundation).ok || !placeExists(foundation, book.place)) return false;
  if (canonicalize(foundation.calendar) !== canonicalize(ledger.calendar)) return false;
  const money = ledger.resources.find((r) => r.resource === book.currency);
  const goods = ledger.resources.find((r) => r.resource === book.grain);
  return money?.kind === "CURRENCY" && goods?.kind === "GOODS";
}

function newDesk(ctx: VillageMarketContext, book: Book): MarketResult<Desk> {
  const { stock } = ctx;
  if (!validMarket(ctx, book)) return err({ code: "INVALID_CONTEXT" });
  const { ledger } = stock;
  const latest =
    "at" in stock ? stock.at : stock.journal.reduce((at, row) => Math.max(at, row.until), 0);
  if (Math.max(latest, ledger.instant) > book.opensAt) return err({ code: "PAST_MARKET" });
  const pending = "pending" in stock ? stock.pending : [];
  if (pending.some((row) => row.at <= book.at)) return err({ code: "PENDING_PAYMENT" });
  const used = ledger.receipts.reduce((max, row) => Math.max(max, row.operationId), 0);
  const nextOperation =
    pending.reduce((max, row) => Math.max(max, row.order.operationId), used) + 1;
  const lots = new Map(stock.lots.map((lot) => [lot.id, lot]));
  const desk: Desk = {
    book,
    ledger,
    lots,
    nextOperation,
    pending,
    held: new Map(),
    reservations: [],
    refused: [],
    draws: [],
    trades: [],
  };
  if (lots.size !== stock.lots.length || !validStock(desk)) return err({ code: "INVALID_CONTEXT" });
  return ok(desk);
}

function prepare(ctx: VillageMarketContext, raw: unknown, method: unknown): MarketResult<Desk> {
  const parsed = marketSchema.safeParse(raw);
  if (!parsed.success || (method !== "SORT" && method !== "INDEX"))
    return err({ code: "INVALID_MARKET" });
  return newDesk(ctx, parsed.data);
}

/**
 * Clear a single book of homogeneous lots. Inputs are the authorized opening, a strict v1
 * proposal document and the sorting method. A structural failure discards the full draft.
 * Individual refusals and explicit releases remain in a successful statement.
 */
export function runVillageMarket(
  ctx: VillageMarketContext,
  raw: unknown,
  method: MarketMethod = "SORT",
): MarketResult<VillageMarket> {
  const prepared = prepare(ctx, raw, method);
  if (!prepared.ok) return prepared;
  const desk = prepared.value;
  if (!admit(desk, applicants(desk, ctx.foundation))) return err({ code: "LEDGER_FAILURE" });
  const authorizations = authorize(desk, method);
  if (!authorizations) return err({ code: "DRAW_FAILURE" });
  if (!settleAll(desk, authorizations) || !validStock(desk)) return err({ code: "LEDGER_FAILURE" });
  const { book, ledger, lots, refused, reservations, draws, trades, pending } = desk;
  return ok({
    ...book,
    profile: 1,
    ledger,
    pending,
    draws,
    authorizations,
    trades,
    realized: trades[0]?.price ?? null,
    orders: book.orders.toSorted((a, b) => a.id - b.id),
    lots: [...lots.values()].sort((a, b) => a.id - b.id),
    refused: refused.sort((a, b) => a.order - b.order),
    reservations: reservations.sort((a, b) => a.reserve - b.reserve),
  });
}

/** Quote visible in the local market, without any private limit, belief or balance. */
export function readVillageMarketQuote(
  foundation: VillageFoundation,
  market: VillageMarket,
  observer: number,
) {
  const { at, place, grain, lotKg, currency, advertised, realized, trades } = market;
  if (!localAccess(foundation, place, observer as ResidentId)) return null;
  return { at, place, grain, lotKg, currency, advertised, realized, volume: trades.length };
}
