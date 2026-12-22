/** Closed unit-order profile and private receipts for the grain market (ECO-04). */
import { z } from "zod";

import type { Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import type { DrawReceipt } from "./draws.ts";
import type { EconomyLot, VillageEconomy } from "./economy-types.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { ResidentId, VillagePlaceId } from "./ids.ts";
import type { LedgerReservationId, VillageLedger } from "./ledger-types.ts";
import type { VillageProduction } from "./production-types.ts";
import type { RoutinePending } from "./routine-schema.ts";
import {
  TRANSACTION_INT_MAX,
  type AccountId,
  type OperationId,
  type ResourceId,
} from "./transaction-types.ts";

/** Dense price range of the four R10 controls, in currency units per homogeneous lot. */
export const MAX_PRICE = 14;
const uint = z.int().min(0).max(TRANSACTION_INT_MAX);
const price = uint.min(1).max(MAX_PRICE);

function id<T extends number>() {
  return uint.transform((n) => (n + 0) as T);
}

const instant = id<Instant>();
const order = {
  id: id<number>(),
  account: id<AccountId>(),
  agent: id<ResidentId>(),
  submittedAt: instant,
  until: instant,
  limit: price,
  expected: price.nullable(),
};
const proposal = z
  .discriminatedUnion("side", [
    z.strictObject({ ...order, side: z.literal("BUY") }),
    z.strictObject({ ...order, side: z.literal("SELL"), lot: id<number>() }),
  ])
  .refine((row) => row.submittedAt < row.until);

export const marketSchema = z
  .strictObject({
    formatVersion: z.literal(1),
    round: id<number>(),
    place: id<VillagePlaceId>(),
    opensAt: instant,
    at: instant,
    grain: id<ResourceId>(),
    currency: id<ResourceId>(),
    lotKg: uint.min(1),
    advertised: price,
    pricing: z.enum(["AUCTION", "POSTED", "ALTERNATE"]),
    drawKey: z.strictObject({ low: id<number>(), high: id<number>() }),
    orders: z.array(proposal).max(300),
  })
  .refine((book) => book.opensAt < book.at && book.currency !== book.grain)
  .refine((book) => new Set(book.orders.map((row) => row.id)).size === book.orders.length);

/** Untrusted market document, including the private estimates of its participants. */
export type VillageMarketRequest = z.input<typeof marketSchema>;
export type Book = z.output<typeof marketSchema>;
export type Proposal = Readonly<z.output<typeof proposal>>;
export type MarketMethod = "SORT" | "INDEX";

/** One immutable checked opening. All holds of this round are released before publication. */
export interface VillageMarketContext {
  readonly foundation: VillageFoundation;
  readonly stock: VillageEconomy | VillageProduction | VillageMarket;
}

/** Expected refusal of an individual order. */
export interface MarketRefusal {
  readonly order: number;
  readonly reason:
    | "UNKNOWN_ACCOUNT"
    | "NO_AUTHORITY"
    | "NOT_LOCAL"
    | "OUTSIDE_WINDOW"
    | "DUPLICATE_PARTICIPANT"
    | "NO_GRAIN"
    | "NO_FUNDS"
    | "INVALID_LOT"
    | "EXPIRED"
    | "UNMATCHED";
}

/** Actual reservation and release operations in the ledger. */
export interface MarketReservation {
  readonly order: number;
  readonly reservation: LedgerReservationId;
  readonly resource: ResourceId;
  readonly quantity: number;
  readonly reserve: OperationId;
  readonly release: OperationId;
  readonly releasedAt: Instant;
}

/** An authorized pairing of the two local order ids, before either transfer. */
export interface MarketAuthorization {
  readonly buyer: number;
  readonly seller: number;
  readonly lot: number;
  readonly price: number;
}

/** Two distinct ledger postings for one authorized pair. */
export interface MarketTrade extends MarketAuthorization {
  readonly grainOperation: OperationId;
  readonly currencyOperation: OperationId;
}

/** Authoritative private statement. Publish only the local quote to a resident. */
export interface VillageMarket extends Readonly<Omit<Book, "orders">> {
  readonly profile: 1;
  readonly orders: readonly Proposal[];
  readonly realized: number | null;
  readonly refused: readonly MarketRefusal[];
  readonly reservations: readonly MarketReservation[];
  readonly draws: readonly DrawReceipt[];
  readonly authorizations: readonly MarketAuthorization[];
  readonly trades: readonly MarketTrade[];
  readonly lots: readonly EconomyLot[];
  readonly ledger: VillageLedger;
  readonly pending: readonly RoutinePending[];
}

/** A structural failure discards the round and leaves its opening intact. */
export interface MarketError {
  readonly code:
    | "INVALID_MARKET"
    | "INVALID_CONTEXT"
    | "PAST_MARKET"
    | "PENDING_PAYMENT"
    | "DRAW_FAILURE"
    | "LEDGER_FAILURE";
}

export type MarketResult<T> = Result<T, MarketError>;
export type Hold = Omit<MarketReservation, "release" | "releasedAt">;

/** Private scratch space for a single execution. */
export interface Desk {
  readonly book: Book;
  ledger: VillageLedger;
  readonly lots: Map<number, EconomyLot>;
  nextOperation: number;
  readonly held: Map<number, Hold>;
  readonly reservations: MarketReservation[];
  readonly refused: MarketRefusal[];
  readonly draws: DrawReceipt[];
  readonly trades: MarketTrade[];
  readonly pending: readonly RoutinePending[];
}
