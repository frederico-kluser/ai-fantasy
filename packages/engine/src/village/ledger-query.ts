/**
 * Read queries over a validated village ledger (ADR 0043, LAR-04): balances of
 * one account, balances of a person or family, account and obligation books,
 * and the resource report that closes every resource by origin and
 * destination. Queries never write and never throw for an unknown id.
 */
import {
  LEDGER_SINKS,
  LEDGER_SOURCES,
  type LedgerAccount,
  type LedgerAccountBook,
  type LedgerBalanceRow,
  type LedgerEntry,
  type LedgerHolder,
  type LedgerObligationBook,
  type LedgerObligationReport,
  type LedgerResource,
  type LedgerResourceAccountRow,
  type LedgerResourceReport,
  type LedgerSinkTotal,
  type LedgerSource,
  type LedgerSourceTotal,
  type ObligationId,
  type VillageLedger,
  type VillageLedgerReport,
} from "./ledger-types.ts";
import { balanceAmountOf, sameLedgerHolder } from "./ledger-shared.ts";
import type { AccountId, ResourceId } from "./transaction-types.ts";

/** Balance of one account in one resource; an unknown pair reads zero. */
export function balanceOf(ledger: VillageLedger, account: AccountId, resource: ResourceId): number {
  return balanceAmountOf(ledger.balances, account, resource);
}

/** Sum of active reservations of one account in one resource. */
export function reservedOf(
  ledger: VillageLedger,
  account: AccountId,
  resource: ResourceId,
): number {
  return ledger.reservations
    .filter((entry) => entry.account === account && entry.resource === resource)
    .reduce((sum, entry) => sum + entry.quantity, 0);
}

/** Balance available for new orders: balance minus active reservations. */
export function freeBalanceOf(
  ledger: VillageLedger,
  account: AccountId,
  resource: ResourceId,
): number {
  return balanceOf(ledger, account, resource) - reservedOf(ledger, account, resource);
}

function balanceRow(
  ledger: VillageLedger,
  account: AccountId,
  definition: LedgerResource,
): LedgerBalanceRow {
  const amount = balanceOf(ledger, account, definition.resource);
  const reserved = reservedOf(ledger, account, definition.resource);
  return { resource: definition.resource, amount, reserved, free: amount - reserved };
}

function accountRows(ledger: VillageLedger, account: AccountId): readonly LedgerBalanceRow[] {
  return ledger.resources.map((definition) => balanceRow(ledger, account, definition));
}

function accountsOfHolder(ledger: VillageLedger, holder: LedgerHolder): readonly LedgerAccount[] {
  return ledger.accounts.filter((entry) => sameLedgerHolder(entry.holder, holder));
}

/**
 * Balances of a person or family across its accounts, one row per declared
 * resource. A holder without an account reads an empty list.
 */
export function holderBalances(
  ledger: VillageLedger,
  holder: LedgerHolder,
): readonly LedgerBalanceRow[] {
  const accounts = accountsOfHolder(ledger, holder);
  if (accounts.length === 0) return [];
  return ledger.resources.map((definition) => {
    const amount = accounts.reduce(
      (sum, account) => sum + balanceOf(ledger, account.account, definition.resource),
      0,
    );
    const reserved = accounts.reduce(
      (sum, account) => sum + reservedOf(ledger, account.account, definition.resource),
      0,
    );
    return { resource: definition.resource, amount, reserved, free: amount - reserved };
  });
}

function entryTouchesAccount(entry: LedgerEntry, account: AccountId): boolean {
  return (
    (entry.from.kind === "ACCOUNT" && entry.from.account === account) ||
    (entry.to.kind === "ACCOUNT" && entry.to.account === account)
  );
}

/** Journal, balances and obligations of one account, or null when unknown. */
export function accountLedger(ledger: VillageLedger, account: AccountId): LedgerAccountBook | null {
  const record = ledger.accounts.find((entry) => entry.account === account);
  if (record === undefined) return null;
  return {
    account: record.account,
    holder: record.holder,
    balances: accountRows(ledger, account),
    entries: ledger.entries.filter((entry) => entryTouchesAccount(entry, account)),
    obligations: ledger.obligations.filter(
      (entry) => entry.debtor === account || entry.creditor === account,
    ),
  };
}

/** Obligation, its debt and right, and its journal entries, or null when unknown. */
export function obligationLedger(
  ledger: VillageLedger,
  obligation: ObligationId,
): LedgerObligationBook | null {
  const record = ledger.obligations.find((entry) => entry.id === obligation);
  if (record === undefined) return null;
  return {
    obligation: record,
    debt: record.outstanding,
    right: record.outstanding,
    entries: ledger.entries.filter((entry) => entry.obligation === record.id),
  };
}

function sourceAmount(ledger: VillageLedger, resource: ResourceId, source: LedgerSource): number {
  return ledger.entries
    .filter(
      (entry) =>
        entry.resource === resource && entry.from.kind === "SOURCE" && entry.from.source === source,
    )
    .reduce((sum, entry) => sum + entry.amount, 0);
}

function sinkAmount(ledger: VillageLedger, resource: ResourceId): number {
  return ledger.entries
    .filter((entry) => entry.resource === resource && entry.to.kind === "SINK")
    .reduce((sum, entry) => sum + entry.amount, 0);
}

function resourceAccountRows(
  ledger: VillageLedger,
  resource: ResourceId,
): readonly LedgerResourceAccountRow[] {
  const rows: LedgerResourceAccountRow[] = [];
  for (const account of ledger.accounts) {
    const balance = balanceOf(ledger, account.account, resource);
    const reserved = reservedOf(ledger, account.account, resource);
    if (balance > 0 || reserved > 0) {
      rows.push({ account: account.account, balance, reserved, free: balance - reserved });
    }
  }
  return rows;
}

function resourceReport(ledger: VillageLedger, definition: LedgerResource): LedgerResourceReport {
  const sources: readonly LedgerSourceTotal[] = LEDGER_SOURCES.map((source) => ({
    source,
    amount: sourceAmount(ledger, definition.resource, source),
  }));
  const sinks: readonly LedgerSinkTotal[] = LEDGER_SINKS.map((sink) => ({
    sink,
    amount: sinkAmount(ledger, definition.resource),
  }));
  const accounts = resourceAccountRows(ledger, definition.resource);
  const total = accounts.reduce((sum, row) => sum + row.balance, 0);
  const externalIn = sources.reduce((sum, row) => sum + row.amount, 0);
  const externalOut = sinks.reduce((sum, row) => sum + row.amount, 0);
  return {
    resource: definition.resource,
    kind: definition.kind,
    accounts,
    sources,
    sinks,
    total,
    externalIn,
    externalOut,
    closes: total === externalIn - externalOut,
  };
}

/** Resource ledger rows in declared resource order. */
export function resourceLedger(ledger: VillageLedger): readonly LedgerResourceReport[] {
  return ledger.resources.map((definition) => resourceReport(ledger, definition));
}

function obligationReport(ledger: VillageLedger, resource: ResourceId): LedgerObligationReport {
  const rows = ledger.obligations.filter((entry) => entry.resource === resource);
  const outstanding = rows.reduce((sum, entry) => sum + entry.outstanding, 0);
  return { resource, count: rows.length, debt: outstanding, right: outstanding };
}

/** Full resource and obligation report with the closure flag of each resource. */
export function ledgerReport(ledger: VillageLedger): VillageLedgerReport {
  const resources = resourceLedger(ledger);
  const obligations = ledger.resources
    .filter((entry) => entry.kind === "CURRENCY")
    .map((entry) => obligationReport(ledger, entry.resource));
  const resourcesClose = resources.every((row) => row.closes);
  const obligationsClose = obligations.every((row) => row.debt === row.right);
  return { resources, obligations, closes: resourcesClose && obligationsClose };
}
