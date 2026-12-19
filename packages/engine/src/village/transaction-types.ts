/**
 * Public values of the village transaction contract (village.md §3.4 and §4.2,
 * ADR 0037, TEM-04). Identifiers are unsigned 32-bit safe integers because the
 * named tie-break draw uses them in the addressed draw profile of TEM-02; the
 * reducer works only with integers, never with a clock, randomness outside the
 * draw ledger or presentation data.
 */
import type { DrawError, DrawKey, DrawLedger, DrawReceipt } from "./draws.ts";
import type { Instant } from "./calendar.ts";
import type { SchedulePhase } from "./schedule.ts";

/** Id of an external entry or command; the same id and content are idempotent. */
export type OperationId = number & { readonly __brand: "VillageOperationId" };

/** Id of an applied causal effect; ids only grow and are never recycled. */
export type EffectId = number & { readonly __brand: "VillageEffectId" };

/** Id of a balance holder (resident, household or institution). */
export type AccountId = number & { readonly __brand: "VillageAccountId" };

/** Id of a reservable resource (a room, a bed, a place, a tool). */
export type ResourceId = number & { readonly __brand: "VillageResourceId" };

/** Id of one active reservation interval; ids only grow and are never recycled. */
export type ReservationId = number & { readonly __brand: "VillageReservationId" };

/** Largest identifier and instant of the transaction profile (u32). */
export const TRANSACTION_INT_MAX = 4_294_967_295;

/** Stable purpose code of the named tie-break draw among equal claims. */
export const TRANSACTION_TIE_BREAK_PURPOSE = 1;

/** Stable cause code of the named tie-break draw among equal claims. */
export const TRANSACTION_TIE_BREAK_CAUSE = 0;

/** A facility and its capacity in simultaneous slots. */
export interface TransactionResource {
  readonly resource: ResourceId;
  /** Positive integer number of simultaneous holders. */
  readonly capacity: number;
}

/** One non-negative balance; an account absent from the state has zero. */
export interface TransactionBalance {
  readonly account: AccountId;
  readonly amount: number;
}

/** Foundation values needed to open the transaction state of a campaign. */
export interface TransactionFoundation {
  readonly instant: Instant;
  readonly drawKey: DrawKey;
  readonly balances: readonly TransactionBalance[];
  readonly resources: readonly TransactionResource[];
}

/** One active reservation of an interval `[start, end)` of a resource. */
export interface TransactionReservation {
  readonly id: ReservationId;
  readonly resource: ResourceId;
  readonly holder: AccountId;
  readonly quantity: number;
  readonly start: Instant;
  readonly end: Instant;
  readonly operationId: OperationId;
  readonly line: number;
  /** The effect that created the reservation; a release cites it. */
  readonly createdBy: EffectId;
}

/** A request line to hold `quantity` slots of a resource in `[start, end)`. */
export interface ReserveLine {
  readonly kind: "RESERVE";
  readonly resource: ResourceId;
  readonly holder: AccountId;
  readonly quantity: number;
  readonly start: Instant;
  readonly end: Instant;
}

/** A request line to move balance between two counterparties. */
export interface TransferLine {
  readonly kind: "TRANSFER";
  readonly from: AccountId;
  readonly to: AccountId;
  readonly amount: number;
}

/** One effect line of an intention; lines apply in array order. */
export type TransactionLine = ReserveLine | TransferLine;

/** An external balance shock applied in `APPLY_SHOCKS`. */
export interface TransactionShock {
  readonly operationId: OperationId;
  readonly account: AccountId;
  readonly delta: number;
  readonly cause: EffectId | null;
}

/** A valid contract presented at its due instant, settled in `SETTLE_TRANSFERS`. */
export interface TransactionContract {
  readonly operationId: OperationId;
  readonly debtor: AccountId;
  readonly creditor: AccountId;
  readonly amount: number;
  readonly cause: EffectId | null;
}

/** An intention collected in `COLLECT_INTENTS` and arbitrated in `ARBITRATE`. */
export interface TransactionIntention {
  readonly operationId: OperationId;
  /** Declared right: zero is ineligible; a larger value beats a smaller one. */
  readonly right: number;
  readonly urgency: number;
  /** Latest accepted use instant; null has the lowest priority. */
  readonly deadline: Instant | null;
  /** Continuous eligible waiting in seconds; a larger value wins. */
  readonly waiting: number;
  readonly cause: EffectId | null;
  readonly lines: readonly TransactionLine[];
}

/** The typed entries of one transaction at an instant. */
export interface TransactionInput {
  readonly instant: Instant;
  readonly shocks?: readonly TransactionShock[];
  readonly contracts?: readonly TransactionContract[];
  readonly intentions?: readonly TransactionIntention[];
}

/** Kind of a processed entry, kept in its receipt for diagnosis. */
export type TransactionEntryKind = "SHOCK" | "CONTRACT" | "INTENTION";

/** Status of an operation receipt. */
export type TransactionReceiptStatus = "APPLIED" | "REFUSED" | "OVERDUE" | "CONFLICT";

/** Why an operation or a claim was refused, with the conflicting cause. */
export type TransactionConflict =
  | { readonly code: "OPERATION_CONFLICT"; readonly existingContentHash: string | null }
  | { readonly code: "NO_RIGHT" }
  | { readonly code: "DEADLINE_PASSED"; readonly deadline: Instant }
  | { readonly code: "INVALID_INTERVAL"; readonly line: number; readonly resource: ResourceId }
  | { readonly code: "UNKNOWN_RESOURCE"; readonly line: number; readonly resource: ResourceId }
  | {
      readonly code: "SLOT_UNAVAILABLE";
      readonly line: number;
      readonly resource: ResourceId;
      readonly required: number;
      readonly available: number;
      readonly blockingReservation: ReservationId | null;
      readonly blockingOperation: OperationId | null;
    }
  | {
      readonly code: "INSUFFICIENT_BALANCE";
      readonly line: number;
      readonly account: AccountId;
      readonly required: number;
      readonly available: number;
    }
  | { readonly code: "SELF_TRANSFER"; readonly line: number; readonly account: AccountId }
  | {
      readonly code: "AMOUNT_OVERFLOW";
      readonly line: number;
      readonly account: AccountId;
      readonly required: number;
      readonly available: number;
    };

/** The receipt of one operation, including refusals and conflicts. */
export interface TransactionReceipt {
  readonly operationId: OperationId;
  readonly contentHash: string;
  readonly kind: TransactionEntryKind;
  readonly status: TransactionReceiptStatus;
  readonly instant: Instant;
  readonly effects: readonly EffectId[];
  readonly conflict: TransactionConflict | null;
}

/** Common fields of an applied causal effect. */
export interface TransactionEffectHeader {
  readonly id: EffectId;
  readonly instant: Instant;
  readonly phase: SchedulePhase;
  readonly operationId: OperationId | null;
  readonly line: number | null;
  /** Earlier effects that caused this one; every id is strictly smaller. */
  readonly causes: readonly EffectId[];
}

/** One entry of the causal registry: a balance move, reservation, release or overdue fact. */
export type TransactionEffect =
  | (TransactionEffectHeader & {
      readonly kind: "BALANCE";
      readonly account: AccountId;
      readonly delta: number;
    })
  | (TransactionEffectHeader & {
      readonly kind: "RESERVE";
      readonly resource: ResourceId;
      readonly holder: AccountId;
      readonly quantity: number;
      readonly start: Instant;
      readonly end: Instant;
      readonly reservation: ReservationId;
    })
  | (TransactionEffectHeader & {
      readonly kind: "RELEASE";
      readonly resource: ResourceId;
      readonly holder: AccountId;
      readonly quantity: number;
      readonly start: Instant;
      readonly end: Instant;
      readonly reservation: ReservationId;
    })
  | (TransactionEffectHeader & {
      readonly kind: "OVERDUE";
      readonly debtor: AccountId;
      readonly creditor: AccountId;
      readonly amount: number;
    });

/** Closed transaction state of a village campaign; every collection is ordered. */
export interface TransactionState {
  readonly instant: Instant;
  readonly drawKey: DrawKey;
  readonly balances: readonly TransactionBalance[];
  readonly resources: readonly TransactionResource[];
  readonly reservations: readonly TransactionReservation[];
  readonly nextReservation: number;
  readonly draws: DrawLedger;
  readonly receipts: readonly TransactionReceipt[];
  readonly effects: readonly TransactionEffect[];
  readonly nextEffect: number;
}

/** Outcome of one successful transaction: the closed state and what it produced. */
export interface TransactionOutcome {
  readonly state: TransactionState;
  readonly issued: readonly TransactionReceipt[];
  readonly replayed: readonly TransactionReceipt[];
  readonly effects: readonly TransactionEffect[];
  readonly draws: readonly DrawReceipt[];
}

/** Expected failures that abort the whole transaction and preserve the previous state. */
export type TransactionErrorCode =
  | "INVALID_INSTANT"
  | "PAST_INSTANT"
  | "INVALID_INPUT"
  | "INVALID_FOUNDATION"
  | "FUTURE_REFERENCE"
  | "NEGATIVE_BALANCE"
  | "AMOUNT_OVERFLOW"
  | "EFFECT_EXHAUSTED"
  | "RESERVATION_EXHAUSTED"
  | "DRAW_ERROR";

/** An expected transaction failure with the smallest reproducible diagnosis. */
export interface TransactionError {
  readonly code: TransactionErrorCode;
  readonly instant?: Instant;
  readonly closedAt?: Instant;
  readonly operationId?: OperationId;
  readonly line?: number;
  readonly phase?: SchedulePhase;
  readonly cause?: EffectId;
  readonly account?: AccountId;
  readonly required?: number;
  readonly available?: number;
  readonly drawError?: DrawError;
  readonly field?: string;
  readonly index?: number;
}
