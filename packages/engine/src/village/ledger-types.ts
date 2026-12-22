/**
 * Public values of the village ledger contract (village.md §3.4, §4.2 and §8;
 * ADR 0043, LAR-04). The ledger keeps integer units of each resource per
 * account, the origins and destinations of every movement, reservations,
 * per-obligation debt and right, and operation-keyed receipts. Accounts belong
 * to a resident or household, so a balance can be read per person or family.
 * Every value is canonical integer data; no presentation text, clock,
 * randomness, file or model enters the state.
 */
import type { CalendarSet, CivilDate, Instant, TimeError } from "./calendar.ts";
import type { Deadline } from "./events.ts";
import type { HouseholdId, ResidentId, VillageFactId } from "./ids.ts";
import type { AccountId, OperationId, ResourceId } from "./transaction-types.ts";

/** Version of the canonical village ledger and of its opening document. */
export const LEDGER_FORMAT_VERSION = 1;

/** Kinds of integer unit held by an account: account currency or physical stock. */
export const LEDGER_RESOURCE_KINDS = ["CURRENCY", "GOODS"] as const;

/** Kind of one ledger resource. */
export type LedgerResourceKind = (typeof LEDGER_RESOURCE_KINDS)[number];

/** Closed vocabulary of journal entries. */
export const LEDGER_ENTRY_KINDS = [
  "OPENING",
  "PRODUCTION",
  "LOSS",
  "TRANSFER",
  "LOAN",
  "PAYMENT",
  "CHARGE",
  "FORGIVENESS",
] as const;

/** Kind of one double-entry journal line. */
export type LedgerEntryKind = (typeof LEDGER_ENTRY_KINDS)[number];

/** External origins that create units: the foundation and production. */
export const LEDGER_SOURCES = ["FOUNDATION", "PRODUCTION"] as const;

/** Origin of units entering the ledger. */
export type LedgerSource = (typeof LEDGER_SOURCES)[number];

/** External destinations that destroy units: loss. */
export const LEDGER_SINKS = ["LOSS"] as const;

/** Destination of units leaving the ledger. */
export type LedgerSink = (typeof LEDGER_SINKS)[number];

/** Closed vocabulary of orders accepted by `runLedgerOrders`. */
export const LEDGER_ORDER_KINDS = [
  "PRODUCTION",
  "LOSS",
  "TRANSFER",
  "RESERVE",
  "RELEASE",
  "LOAN",
  "PAYMENT",
] as const;

/** Kind of one ledger order and of its receipt. */
export type LedgerOrderKind = (typeof LEDGER_ORDER_KINDS)[number];

/** ECO-06 records nominal changes internally. Neither is a raw cash order. */
export const LEDGER_RECEIPT_KINDS = [...LEDGER_ORDER_KINDS, "CHARGE", "FORGIVENESS"] as const;

/** Status of an operation receipt. */
export const LEDGER_RECEIPT_STATUSES = ["APPLIED", "REFUSED", "CONFLICT"] as const;

/** Status of an operation receipt. */
export type LedgerReceiptStatus = (typeof LEDGER_RECEIPT_STATUSES)[number];

/** Expected conflicts that refuse one order and keep the rest of the batch. */
export const LEDGER_CONFLICT_CODES = [
  "OPERATION_CONFLICT",
  "UNKNOWN_ACCOUNT",
  "UNKNOWN_RESOURCE",
  "UNKNOWN_OBLIGATION",
  "UNKNOWN_RESERVATION",
  "SELF_TRANSFER",
  "RESOURCE_NOT_CURRENCY",
  "INSUFFICIENT_BALANCE",
  "INSUFFICIENT_FREE",
  "AMOUNT_OVERFLOW",
  "OBLIGATION_SETTLED",
  "OVERPAYMENT",
  "DUPLICATE_DEADLINE",
  "INVALID_DEADLINE",
  "EXCESS_RELEASE",
] as const;

/** Code of a ledger conflict. */
export type LedgerConflictCode = (typeof LEDGER_CONFLICT_CODES)[number];

/** Structural errors that abort the whole ledger batch and preserve the state. */
export const LEDGER_ERROR_CODES = [
  "UNSUPPORTED_LEDGER_VERSION",
  "INVALID_LEDGER_FOUNDATION",
  "INVALID_LEDGER",
  "INVALID_INSTANT",
  "PAST_INSTANT",
  "INVALID_INPUT",
  "ENTRY_EXHAUSTED",
  "OBLIGATION_EXHAUSTED",
  "RESERVATION_EXHAUSTED",
] as const;

/** Code of a structural ledger failure. */
export type LedgerErrorCode = (typeof LEDGER_ERROR_CODES)[number];

/** Id of one obligation; ids only grow and are never recycled. */
export type ObligationId = number & { readonly __brand: "VillageObligationId" };

/** Id of one journal entry; ids only grow and are never recycled. */
export type LedgerEntryId = number & { readonly __brand: "VillageLedgerEntryId" };

/** Id of one stock reservation; ids only grow and are never recycled. */
export type LedgerReservationId = number & { readonly __brand: "VillageLedgerReservationId" };

/** Person or household that owns an account. */
export type LedgerHolder =
  | { readonly kind: "RESIDENT"; readonly resident: ResidentId }
  | { readonly kind: "HOUSEHOLD"; readonly household: HouseholdId };

/** One account and the person or family that owns it. */
export interface LedgerAccount {
  readonly account: AccountId;
  readonly holder: LedgerHolder;
}

/** One integer resource species: an account currency or a physical stock. */
export interface LedgerResource {
  readonly resource: ResourceId;
  readonly kind: LedgerResourceKind;
}

/** A non-negative balance of one account in one resource; absent means zero. */
export interface LedgerBalance {
  readonly account: AccountId;
  readonly resource: ResourceId;
  readonly amount: number;
}

/** One active reservation of a quantity of an account's resource. */
export interface LedgerReservation {
  readonly id: LedgerReservationId;
  readonly account: AccountId;
  readonly resource: ResourceId;
  readonly quantity: number;
  readonly operationId: OperationId;
}

/**
 * One obligation between a debtor and a creditor in a currency. `outstanding`
 * is the nominal debt of the debtor and, by construction, the right of the
 * creditor; partial payments reduce both exactly once.
 */
export interface LedgerObligation {
  readonly id: ObligationId;
  readonly debtor: AccountId;
  readonly creditor: AccountId;
  readonly resource: ResourceId;
  readonly principal: number;
  readonly outstanding: number;
  readonly openedAt: Instant;
  /** Deadline resolved by TEM-01 at the contracting instant. */
  readonly deadline: Deadline;
  /** A managed loan binds its original schedule and any indivisible pledge. */
  readonly credit?:
    | {
        readonly seal: string;
        readonly guarantee: LedgerReservation | null;
        readonly installments: readonly {
          readonly id: number;
          readonly amount: number;
          readonly charge: number;
        }[];
      }
    | undefined;
}

/** Counterparty of a journal entry: an account or an external source/sink. */
export type LedgerParty =
  | { readonly kind: "ACCOUNT"; readonly account: AccountId }
  | { readonly kind: "SOURCE"; readonly source: LedgerSource }
  | { readonly kind: "SINK"; readonly sink: LedgerSink };

/** One movement of cash, goods or a nominal claim between the two parties. */
export interface LedgerEntry {
  readonly id: LedgerEntryId;
  readonly instant: Instant;
  readonly operationId: OperationId | null;
  /** Zero-based position in the operation. V1 posts a single line, openings have no position. */
  readonly line: number | null;
  readonly kind: LedgerEntryKind;
  /** Existing charge added or discharged by this entry, included in amount. */
  readonly allocation?: { readonly installment: number; readonly charges: number } | undefined;
  readonly resource: ResourceId;
  readonly amount: number;
  readonly from: LedgerParty;
  readonly to: LedgerParty;
  readonly obligation: ObligationId | null;
}

/** Why an order or key was refused, with the smallest reproducible diagnosis. */
export type LedgerConflict =
  | { readonly code: "OPERATION_CONFLICT"; readonly existingContentHash: string | null }
  | { readonly code: "UNKNOWN_ACCOUNT"; readonly account: AccountId }
  | { readonly code: "UNKNOWN_RESOURCE"; readonly resource: ResourceId }
  | { readonly code: "UNKNOWN_OBLIGATION"; readonly obligation: ObligationId }
  | { readonly code: "UNKNOWN_RESERVATION"; readonly reservation: LedgerReservationId }
  | { readonly code: "SELF_TRANSFER"; readonly account: AccountId }
  | { readonly code: "RESOURCE_NOT_CURRENCY"; readonly resource: ResourceId }
  | {
      readonly code: "INSUFFICIENT_BALANCE";
      readonly account: AccountId;
      readonly resource: ResourceId;
      readonly required: number;
      readonly available: number;
    }
  | {
      readonly code: "INSUFFICIENT_FREE";
      readonly account: AccountId;
      readonly resource: ResourceId;
      readonly required: number;
      readonly available: number;
      readonly reserved: number;
    }
  | {
      readonly code: "AMOUNT_OVERFLOW";
      readonly account: AccountId;
      readonly resource: ResourceId;
      readonly required: number;
      readonly available: number;
    }
  | { readonly code: "OBLIGATION_SETTLED"; readonly obligation: ObligationId }
  | {
      readonly code: "OVERPAYMENT";
      readonly obligation: ObligationId;
      readonly required: number;
      readonly available: number;
    }
  | {
      readonly code: "DUPLICATE_DEADLINE";
      readonly fact: VillageFactId;
      readonly obligation: ObligationId;
    }
  | { readonly code: "INVALID_DEADLINE"; readonly error: TimeError }
  | {
      readonly code: "EXCESS_RELEASE";
      readonly reservation: LedgerReservationId;
      readonly required: number;
      readonly available: number;
    };

/** The receipt of one order, including refusals and key conflicts. */
export interface LedgerReceipt {
  readonly operationId: OperationId;
  readonly contentHash: string;
  readonly kind: (typeof LEDGER_RECEIPT_KINDS)[number];
  readonly status: LedgerReceiptStatus;
  readonly instant: Instant;
  readonly entries: readonly LedgerEntryId[];
  readonly obligation: ObligationId | null;
  readonly reservation: LedgerReservationId | null;
  readonly conflict: LedgerConflict | null;
}

/** An expected structural failure with the smallest reproducible diagnosis. */
export interface LedgerError {
  readonly code: LedgerErrorCode;
  readonly instant?: Instant;
  readonly closedAt?: Instant;
  readonly index?: number;
  readonly field?: string;
  readonly account?: AccountId;
  readonly resource?: ResourceId;
  readonly obligation?: ObligationId;
  readonly reservation?: LedgerReservationId;
  readonly fact?: VillageFactId;
  readonly required?: number;
  readonly available?: number;
}

interface LedgerOrderBase {
  readonly operationId: OperationId;
}

/** Production of units of a resource into one account. */
export interface ProductionOrder extends LedgerOrderBase {
  readonly kind: "PRODUCTION";
  readonly account: AccountId;
  readonly resource: ResourceId;
  readonly amount: number;
}

/** Loss of units from one account; only free units can be lost. */
export interface LossOrder extends LedgerOrderBase {
  readonly kind: "LOSS";
  readonly account: AccountId;
  readonly resource: ResourceId;
  readonly amount: number;
}

/** Domestic transfer of units of one resource between accounts. */
export interface TransferOrder extends LedgerOrderBase {
  readonly kind: "TRANSFER";
  readonly from: AccountId;
  readonly to: AccountId;
  readonly resource: ResourceId;
  readonly amount: number;
}

/** Reservation of units of an account's own resource. */
export interface ReserveOrder extends LedgerOrderBase {
  readonly kind: "RESERVE";
  readonly account: AccountId;
  readonly resource: ResourceId;
  readonly quantity: number;
}

/** Release of all or part of one active reservation. */
export interface ReleaseOrder extends LedgerOrderBase {
  readonly kind: "RELEASE";
  readonly reservation: LedgerReservationId;
  readonly quantity: number;
}

/** First loan of existing currency, creating an obligation with a due date. */
export interface LoanOrder extends LedgerOrderBase {
  readonly kind: "LOAN";
  readonly creditor: AccountId;
  readonly debtor: AccountId;
  readonly resource: ResourceId;
  readonly amount: number;
  readonly fact: VillageFactId;
  readonly dueDate: CivilDate;
}

/** Payment of an obligation, partial or final, made by its debtor. */
export interface PaymentOrder extends LedgerOrderBase {
  readonly kind: "PAYMENT";
  readonly obligation: ObligationId;
  readonly amount: number;
}

/** One typed order of a ledger batch. */
export type LedgerOrder =
  | ProductionOrder
  | LossOrder
  | TransferOrder
  | ReserveOrder
  | ReleaseOrder
  | LoanOrder
  | PaymentOrder;

/** Typed entries of one ledger batch at an instant. */
export interface LedgerInput {
  readonly instant: Instant;
  readonly orders?: readonly LedgerOrder[];
}

/** Outcome of one accepted ledger batch. */
export interface LedgerOutcome {
  readonly ledger: VillageLedger;
  readonly issued: readonly LedgerReceipt[];
  readonly replayed: readonly LedgerReceipt[];
  readonly entries: readonly LedgerEntry[];
}

/** Opening document of a ledger: accounts, resources and balances from A1. */
export interface VillageLedgerFoundation {
  readonly formatVersion: typeof LEDGER_FORMAT_VERSION;
  readonly accounts: readonly LedgerAccount[];
  readonly resources: readonly LedgerResource[];
  readonly balances: readonly LedgerBalance[];
}

/** Closed and canonical ledger state of one campaign. */
export interface VillageLedger {
  readonly formatVersion: typeof LEDGER_FORMAT_VERSION;
  readonly calendar: CalendarSet;
  readonly instant: Instant;
  readonly accounts: readonly LedgerAccount[];
  readonly resources: readonly LedgerResource[];
  readonly balances: readonly LedgerBalance[];
  readonly reservations: readonly LedgerReservation[];
  readonly obligations: readonly LedgerObligation[];
  readonly entries: readonly LedgerEntry[];
  readonly receipts: readonly LedgerReceipt[];
  readonly nextEntry: number;
  readonly nextObligation: number;
  readonly nextReservation: number;
}

/** Balance, reservation and free quantity of one resource. */
export interface LedgerBalanceRow {
  readonly resource: ResourceId;
  readonly amount: number;
  readonly reserved: number;
  readonly free: number;
}

/** Journal and obligations of one account, read by its ledger book. */
export interface LedgerAccountBook {
  readonly account: AccountId;
  readonly holder: LedgerHolder;
  readonly balances: readonly LedgerBalanceRow[];
  readonly entries: readonly LedgerEntry[];
  readonly obligations: readonly LedgerObligation[];
}

/** Debt, right and entries of one obligation, read by its ledger book. */
export interface LedgerObligationBook {
  readonly obligation: LedgerObligation;
  readonly debt: number;
  readonly right: number;
  readonly entries: readonly LedgerEntry[];
}

/** Balance and reservation of one account within a resource report. */
export interface LedgerResourceAccountRow {
  readonly account: AccountId;
  readonly balance: number;
  readonly reserved: number;
  readonly free: number;
}

/** Units that entered one resource from one external source. */
export interface LedgerSourceTotal {
  readonly source: LedgerSource;
  readonly amount: number;
}

/** Units that left one resource to one external destination. */
export interface LedgerSinkTotal {
  readonly sink: LedgerSink;
  readonly amount: number;
}

/** Resource ledger row: accounts, origins, destinations and closure. */
export interface LedgerResourceReport {
  readonly resource: ResourceId;
  readonly kind: LedgerResourceKind;
  readonly accounts: readonly LedgerResourceAccountRow[];
  readonly sources: readonly LedgerSourceTotal[];
  readonly sinks: readonly LedgerSinkTotal[];
  readonly total: number;
  readonly externalIn: number;
  readonly externalOut: number;
  readonly closes: boolean;
}

/** Debt and right of all obligations in one currency resource. */
export interface LedgerObligationReport {
  readonly resource: ResourceId;
  readonly count: number;
  readonly debt: number;
  readonly right: number;
}

/** Full report of resources and obligations of a ledger. */
export interface VillageLedgerReport {
  readonly resources: readonly LedgerResourceReport[];
  readonly obligations: readonly LedgerObligationReport[];
  readonly closes: boolean;
}
