/**
 * Working copy and record allocation of one ledger batch (ADR 0043, LAR-04).
 * The draft copies only mutable collections; a batch is converted back to the
 * canonical closed ledger only after every order of the batch was resolved.
 */
import type { Instant } from "./calendar.ts";
import type {
  LedgerBalance,
  LedgerEntry,
  LedgerEntryId,
  LedgerObligation,
  LedgerReceipt,
  LedgerReservation,
  LedgerReservationId,
  ObligationId,
  VillageLedger,
} from "./ledger-types.ts";
import {
  balanceAmountOf,
  compareLedgerBalances,
  compareLedgerNumbers,
  compareLedgerReceipts,
} from "./ledger-shared.ts";
import type { AccountId, ResourceId } from "./transaction-types.ts";

/** Mutable collections of one batch over a closed ledger. */
export interface LedgerDraft {
  instant: Instant;
  balances: LedgerBalance[];
  reservations: LedgerReservation[];
  obligations: LedgerObligation[];
  entries: LedgerEntry[];
  receipts: LedgerReceipt[];
  nextEntry: number;
  nextObligation: number;
  nextReservation: number;
}

/** Copies the mutable collections of a closed ledger into a draft. */
export function draftFromLedger(ledger: VillageLedger): LedgerDraft {
  return {
    instant: ledger.instant,
    balances: [...ledger.balances],
    reservations: [...ledger.reservations],
    obligations: [...ledger.obligations],
    entries: [...ledger.entries],
    receipts: [...ledger.receipts],
    nextEntry: ledger.nextEntry,
    nextObligation: ledger.nextObligation,
    nextReservation: ledger.nextReservation,
  };
}

/** Publishes a draft with every collection in canonical order. */
export function ledgerFromDraft(ledger: VillageLedger, draft: LedgerDraft): VillageLedger {
  return {
    formatVersion: ledger.formatVersion,
    calendar: ledger.calendar,
    instant: draft.instant,
    accounts: ledger.accounts,
    resources: ledger.resources,
    balances: [...draft.balances].sort(compareLedgerBalances),
    reservations: [...draft.reservations].sort((first, second) =>
      compareLedgerNumbers(first.id, second.id),
    ),
    obligations: [...draft.obligations].sort((first, second) =>
      compareLedgerNumbers(first.id, second.id),
    ),
    entries: [...draft.entries].sort((first, second) => compareLedgerNumbers(first.id, second.id)),
    receipts: [...draft.receipts].sort(compareLedgerReceipts),
    nextEntry: draft.nextEntry,
    nextObligation: draft.nextObligation,
    nextReservation: draft.nextReservation,
  };
}

/** Balance of one account in one resource inside a draft. */
export function balanceOfDraft(
  draft: LedgerDraft,
  account: AccountId,
  resource: ResourceId,
): number {
  return balanceAmountOf(draft.balances, account, resource);
}

/** Sum of active reservations of one account in one resource. */
export function reservedOfDraft(
  draft: LedgerDraft,
  account: AccountId,
  resource: ResourceId,
): number {
  return draft.reservations
    .filter((entry) => entry.account === account && entry.resource === resource)
    .reduce((sum, entry) => sum + entry.quantity, 0);
}

/** Sets one balance, removing the entry when it reaches zero. */
export function setDraftBalance(
  draft: LedgerDraft,
  account: AccountId,
  resource: ResourceId,
  amount: number,
): void {
  const index = draft.balances.findIndex(
    (entry) => entry.account === account && entry.resource === resource,
  );
  if (amount === 0) {
    if (index !== -1) draft.balances.splice(index, 1);
    return;
  }
  if (index === -1) {
    draft.balances.push({ account, resource, amount });
    return;
  }
  draft.balances[index] = { account, resource, amount };
}

/** Appends one journal entry with the next id and returns it. */
export function appendLedgerEntry(
  draft: LedgerDraft,
  fields: Omit<LedgerEntry, "id">,
): LedgerEntry {
  const entry: LedgerEntry = { ...fields, id: draft.nextEntry as LedgerEntryId };
  draft.nextEntry += 1;
  draft.entries.push(entry);
  return entry;
}

/** Allocates the next obligation id. */
export function takeObligationId(draft: LedgerDraft): ObligationId {
  const id = draft.nextObligation as ObligationId;
  draft.nextObligation += 1;
  return id;
}

/** Allocates the next reservation id. */
export function takeReservationId(draft: LedgerDraft): LedgerReservationId {
  const id = draft.nextReservation as LedgerReservationId;
  draft.nextReservation += 1;
  return id;
}
