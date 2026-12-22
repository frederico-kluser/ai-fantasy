/**
 * Versioned shapes of the village ledger opening and closed state (ADR 0043,
 * LAR-04). External data passes the strict schema and then the semantic checks
 * of the ledger; an unknown version, malformed shape or broken closure is a
 * typed failure, never a partially accepted document.
 */
import { z } from "zod";

import { err, ok, type Result } from "../domain/result.ts";
import type { CalendarVersionId } from "./calendar.ts";
import type { HouseholdId, ResidentId, VillageFactId } from "./ids.ts";
import { checkLedgerOpeningShape, checkVillageLedger } from "./ledger-check.ts";
import { ledgerFailure } from "./ledger-shared.ts";
import {
  LEDGER_ENTRY_KINDS,
  LEDGER_FORMAT_VERSION,
  LEDGER_RECEIPT_KINDS,
  LEDGER_RECEIPT_STATUSES,
  LEDGER_RESOURCE_KINDS,
  LEDGER_SINKS,
  LEDGER_SOURCES,
  type LedgerEntryId,
  type LedgerError,
  type LedgerReservationId,
  type ObligationId,
  type VillageLedger,
  type VillageLedgerFoundation,
} from "./ledger-types.ts";
import type { AccountId, OperationId, ResourceId } from "./transaction-types.ts";
import { TRANSACTION_INT_MAX } from "./transaction-types.ts";
import { calendarSetSchema, civilDateSchema, instantSchema } from "./schema.ts";

function brandedId<T extends number>() {
  return z
    .int()
    .min(0)
    .max(TRANSACTION_INT_MAX)
    .transform((value) => (value + 0) as T);
}

const accountIdSchema = brandedId<AccountId>();
const resourceIdSchema = brandedId<ResourceId>();
const operationIdSchema = brandedId<OperationId>();
const obligationIdSchema = brandedId<ObligationId>();
const entryIdSchema = brandedId<LedgerEntryId>();
const reservationIdSchema = brandedId<LedgerReservationId>();
const residentIdSchema = brandedId<ResidentId>();
const householdIdSchema = brandedId<HouseholdId>();
const factIdSchema = brandedId<VillageFactId>();
const calendarVersionIdSchema = brandedId<CalendarVersionId>();

const amountSchema = z.int().min(1);
const holderSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("RESIDENT"), resident: residentIdSchema }),
  z.strictObject({ kind: z.literal("HOUSEHOLD"), household: householdIdSchema }),
]);

const accountSchema = z.strictObject({ account: accountIdSchema, holder: holderSchema });
const resourceSchema = z.strictObject({
  resource: resourceIdSchema,
  kind: z.enum(LEDGER_RESOURCE_KINDS),
});
const balanceSchema = z.strictObject({
  account: accountIdSchema,
  resource: resourceIdSchema,
  amount: amountSchema,
});

const deadlineSchema = z.strictObject({
  id: factIdSchema,
  contractedAt: instantSchema,
  ruleVersion: calendarVersionIdSchema,
  dueDate: civilDateSchema,
  due: instantSchema,
});

const reservationSchema = z.strictObject({
  id: reservationIdSchema,
  account: accountIdSchema,
  resource: resourceIdSchema,
  quantity: amountSchema,
  operationId: operationIdSchema,
});

const obligationSchema = z.strictObject({
  id: obligationIdSchema,
  debtor: accountIdSchema,
  creditor: accountIdSchema,
  resource: resourceIdSchema,
  principal: amountSchema,
  outstanding: z.int().min(0),
  openedAt: instantSchema,
  deadline: deadlineSchema,
  credit: z
    .strictObject({
      seal: z.string().regex(/^[0-9a-f]{16}$/),
      guarantee: reservationSchema.nullable(),
      installments: z
        .array(
          z.strictObject({ id: z.uint32().positive(), amount: amountSchema, charge: z.uint32() }),
        )
        .min(1)
        .max(120),
    })
    .optional(),
});

const partySchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("ACCOUNT"), account: accountIdSchema }),
  z.strictObject({ kind: z.literal("SOURCE"), source: z.enum(LEDGER_SOURCES) }),
  z.strictObject({ kind: z.literal("SINK"), sink: z.enum(LEDGER_SINKS) }),
]);

const entrySchema = z.strictObject({
  id: entryIdSchema,
  instant: instantSchema,
  operationId: operationIdSchema.nullable(),
  line: z.int().min(0).nullable(),
  kind: z.enum(LEDGER_ENTRY_KINDS),
  allocation: z
    .strictObject({ installment: z.uint32().positive(), charges: z.uint32() })
    .optional(),
  resource: resourceIdSchema,
  amount: amountSchema,
  from: partySchema,
  to: partySchema,
  obligation: obligationIdSchema.nullable(),
});

const conflictSchema = z.discriminatedUnion("code", [
  z.strictObject({
    code: z.literal("OPERATION_CONFLICT"),
    existingContentHash: z.string().nullable(),
  }),
  z.strictObject({ code: z.literal("UNKNOWN_ACCOUNT"), account: accountIdSchema }),
  z.strictObject({ code: z.literal("UNKNOWN_RESOURCE"), resource: resourceIdSchema }),
  z.strictObject({ code: z.literal("UNKNOWN_OBLIGATION"), obligation: obligationIdSchema }),
  z.strictObject({ code: z.literal("UNKNOWN_RESERVATION"), reservation: reservationIdSchema }),
  z.strictObject({ code: z.literal("SELF_TRANSFER"), account: accountIdSchema }),
  z.strictObject({ code: z.literal("RESOURCE_NOT_CURRENCY"), resource: resourceIdSchema }),
  z.strictObject({
    code: z.literal("INSUFFICIENT_BALANCE"),
    account: accountIdSchema,
    resource: resourceIdSchema,
    required: amountSchema,
    available: z.int().min(0),
  }),
  z.strictObject({
    code: z.literal("INSUFFICIENT_FREE"),
    account: accountIdSchema,
    resource: resourceIdSchema,
    required: amountSchema,
    available: z.int().min(0),
    reserved: z.int().min(0),
  }),
  z.strictObject({
    code: z.literal("AMOUNT_OVERFLOW"),
    account: accountIdSchema,
    resource: resourceIdSchema,
    required: amountSchema,
    available: z.int().min(0),
  }),
  z.strictObject({ code: z.literal("OBLIGATION_SETTLED"), obligation: obligationIdSchema }),
  z.strictObject({
    code: z.literal("OVERPAYMENT"),
    obligation: obligationIdSchema,
    required: amountSchema,
    available: z.int().min(0),
  }),
  z.strictObject({
    code: z.literal("DUPLICATE_DEADLINE"),
    fact: factIdSchema,
    obligation: obligationIdSchema,
  }),
  z.strictObject({
    code: z.literal("INVALID_DEADLINE"),
    error: z.enum([
      "INVALID_INSTANT",
      "INVALID_DATE",
      "NONEXISTENT_DATE",
      "OUT_OF_CALENDAR_RANGE",
      "AMBIGUOUS_DATE",
      "UNKNOWN_CALENDAR_VERSION",
      "INVALID_CALENDAR",
      "BEFORE_BIRTH",
      "BEFORE_CONTRACT",
      "OUT_OF_RANGE",
    ]),
  }),
  z.strictObject({
    code: z.literal("EXCESS_RELEASE"),
    reservation: reservationIdSchema,
    required: amountSchema,
    available: z.int().min(0),
  }),
]);

const receiptSchema = z.strictObject({
  operationId: operationIdSchema,
  contentHash: z.string(),
  kind: z.enum(LEDGER_RECEIPT_KINDS),
  status: z.enum(LEDGER_RECEIPT_STATUSES),
  instant: instantSchema,
  entries: z.array(entryIdSchema),
  obligation: obligationIdSchema.nullable(),
  reservation: reservationIdSchema.nullable(),
  conflict: conflictSchema.nullable(),
});

/** Shape of the ledger opening document; semantics are checked separately. */
export const villageLedgerFoundationSchema = z.strictObject({
  formatVersion: z.literal(LEDGER_FORMAT_VERSION),
  accounts: z.array(accountSchema),
  resources: z.array(resourceSchema),
  balances: z.array(balanceSchema),
});

/** Shape of the closed ledger state; semantics and closure are checked separately. */
export const villageLedgerSchema = z.strictObject({
  formatVersion: z.literal(LEDGER_FORMAT_VERSION),
  calendar: calendarSetSchema,
  instant: instantSchema,
  accounts: z.array(accountSchema),
  resources: z.array(resourceSchema),
  balances: z.array(balanceSchema),
  reservations: z.array(reservationSchema),
  obligations: z.array(obligationSchema),
  entries: z.array(entrySchema),
  receipts: z.array(receiptSchema),
  nextEntry: z.int().min(0),
  nextObligation: z.int().min(0),
  nextReservation: z.int().min(0),
});

const versionProbeSchema = z.object({ formatVersion: z.number() });

/**
 * Parses a ledger opening: an unknown version is UNSUPPORTED_LEDGER_VERSION, a
 * shape or canonical-order failure is INVALID_LEDGER_FOUNDATION.
 */
export function parseVillageLedgerFoundation(
  raw: unknown,
): Result<VillageLedgerFoundation, LedgerError> {
  const probe = versionProbeSchema.safeParse(raw);
  if (probe.success && probe.data.formatVersion !== LEDGER_FORMAT_VERSION) {
    return err(ledgerFailure("UNSUPPORTED_LEDGER_VERSION"));
  }
  const parsed = villageLedgerFoundationSchema.safeParse(raw);
  if (!parsed.success) return err(ledgerFailure("INVALID_LEDGER_FOUNDATION"));
  const failure = checkLedgerOpeningShape(parsed.data);
  return failure === null ? ok(parsed.data) : err(failure);
}

/**
 * Parses a serialized ledger: an unknown version is UNSUPPORTED_LEDGER_VERSION,
 * a shape failure is INVALID_LEDGER, and semantic checks return the first
 * broken invariant without accepting the document.
 */
export function parseVillageLedger(raw: unknown): Result<VillageLedger, LedgerError> {
  const probe = versionProbeSchema.safeParse(raw);
  if (probe.success && probe.data.formatVersion !== LEDGER_FORMAT_VERSION) {
    return err(ledgerFailure("UNSUPPORTED_LEDGER_VERSION"));
  }
  const parsed = villageLedgerSchema.safeParse(raw);
  if (!parsed.success) return err(ledgerFailure("INVALID_LEDGER"));
  return checkVillageLedger(parsed.data);
}
