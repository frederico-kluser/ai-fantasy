/**
 * Semantic closure of obligations and journal entries (ADR 0043, LAR-04):
 * obligations keep a TEM-01 deadline and a debt equal to the creditor's right,
 * entries reproduce every account balance and every obligation, and receipts
 * are checked in `ledger-check-receipts.ts`.
 */
import { validCreditJournal } from "./credit-check.ts";
import { contractDeadline } from "./events.ts";
import {
  LEDGER_ENTRY_KINDS,
  LEDGER_SINKS,
  LEDGER_SOURCES,
  type LedgerEntry,
  type LedgerError,
  type LedgerObligation,
  type LedgerParty,
  type VillageLedger,
} from "./ledger-types.ts";
import {
  invalidLedger,
  isLedgerInt,
  isNonNegativeLedgerInt,
  isPositiveLedgerAmount,
  ledgerAccountExists,
  ledgerResourceExists,
  ledgerResourceKind,
} from "./ledger-shared.ts";
import { receiptsFailure } from "./ledger-check-receipts.ts";
import type { AccountId, ResourceId } from "./transaction-types.ts";

function accountOf(party: LedgerParty): AccountId | null {
  return party.kind === "ACCOUNT" ? party.account : null;
}

function isAccount(party: LedgerParty): boolean {
  return party.kind === "ACCOUNT";
}

function isSource(party: LedgerParty, source: (typeof LEDGER_SOURCES)[number]): boolean {
  return party.kind === "SOURCE" && party.source === source;
}

function isSink(party: LedgerParty): boolean {
  return party.kind === "SINK";
}

function pairKey(account: AccountId, resource: ResourceId): string {
  return `${account}:${resource}`;
}

function deadlineFailure(ledger: VillageLedger, obligation: LedgerObligation): LedgerError | null {
  const deadline = obligation.deadline;
  if (
    !isLedgerInt(deadline.id) ||
    deadline.contractedAt !== obligation.openedAt ||
    !isLedgerInt(deadline.ruleVersion) ||
    !isLedgerInt(deadline.due)
  ) {
    return invalidLedger("obligations", { obligation: obligation.id });
  }
  const resolved = contractDeadline(ledger.calendar, {
    id: deadline.id,
    contractedAt: deadline.contractedAt,
    dueDate: deadline.dueDate,
  });
  if (!resolved.ok) return invalidLedger("obligations", { obligation: obligation.id });
  if (resolved.value.ruleVersion !== deadline.ruleVersion || resolved.value.due !== deadline.due) {
    return invalidLedger("obligations", { obligation: obligation.id });
  }
  return null;
}

function obligationRefsFailure(
  ledger: VillageLedger,
  obligation: LedgerObligation,
): LedgerError | null {
  const invalid =
    !ledgerAccountExists(ledger.accounts, obligation.debtor) ||
    !ledgerAccountExists(ledger.accounts, obligation.creditor) ||
    obligation.debtor === obligation.creditor ||
    ledgerResourceKind(ledger.resources, obligation.resource) !== "CURRENCY";
  return invalid ? invalidLedger("obligations", { obligation: obligation.id }) : null;
}

function obligationValueFailure(
  ledger: VillageLedger,
  obligation: LedgerObligation,
): LedgerError | null {
  const invalid =
    !isPositiveLedgerAmount(obligation.principal) ||
    !isNonNegativeLedgerInt(obligation.outstanding) ||
    !isLedgerInt(obligation.openedAt) ||
    obligation.openedAt > ledger.instant;
  if (invalid) return invalidLedger("obligations", { obligation: obligation.id });
  return deadlineFailure(ledger, obligation);
}

function obligationFailure(
  ledger: VillageLedger,
  obligation: LedgerObligation,
  index: number,
  facts: Set<number>,
): LedgerError | null {
  if (!isLedgerInt(obligation.id) || obligation.id !== index) {
    return invalidLedger("obligations", { obligation: obligation.id });
  }
  const refs = obligationRefsFailure(ledger, obligation);
  if (refs !== null) return refs;
  const values = obligationValueFailure(ledger, obligation);
  if (values !== null) return values;
  if (facts.has(obligation.deadline.id)) {
    return invalidLedger("obligations", { obligation: obligation.id });
  }
  facts.add(obligation.deadline.id);
  return null;
}

function obligationsFailure(ledger: VillageLedger): LedgerError | null {
  if (!isLedgerInt(ledger.nextObligation) || ledger.nextObligation !== ledger.obligations.length) {
    return invalidLedger("obligations");
  }
  const facts = new Set<number>();
  for (const [index, obligation] of ledger.obligations.entries()) {
    const failure = obligationFailure(ledger, obligation, index, facts);
    if (failure !== null) return failure;
  }
  return null;
}

function partyFailure(ledger: VillageLedger, party: LedgerParty): LedgerError | null {
  if (party.kind === "ACCOUNT") {
    return ledgerAccountExists(ledger.accounts, party.account)
      ? null
      : invalidLedger("entries", { account: party.account });
  }
  if (party.kind === "SOURCE") {
    return LEDGER_SOURCES.includes(party.source) ? null : invalidLedger("entries");
  }
  return LEDGER_SINKS.includes(party.sink) ? null : invalidLedger("entries");
}

function entryOperationFailure(entry: LedgerEntry): LedgerError | null {
  const base = { index: entry.id };
  if (entry.kind === "OPENING") {
    return entry.operationId !== null || entry.line !== null
      ? invalidLedger("entries", base)
      : null;
  }
  const invalid =
    entry.operationId === null ||
    !isLedgerInt(entry.operationId) ||
    entry.line === null ||
    !isNonNegativeLedgerInt(entry.line);
  return invalid ? invalidLedger("entries", base) : null;
}

function entryHeaderFailure(
  ledger: VillageLedger,
  entry: LedgerEntry,
  index: number,
): LedgerError | null {
  const base = { index };
  if (!isLedgerInt(entry.id) || entry.id !== index) return invalidLedger("entries", base);
  const invalid =
    !isLedgerInt(entry.instant) ||
    entry.instant > ledger.instant ||
    !LEDGER_ENTRY_KINDS.includes(entry.kind) ||
    !ledgerResourceExists(ledger.resources, entry.resource) ||
    !isPositiveLedgerAmount(entry.amount);
  if (invalid) return invalidLedger("entries", base);
  if (partyFailure(ledger, entry.from) !== null || partyFailure(ledger, entry.to) !== null) {
    return invalidLedger("entries", base);
  }
  return entryOperationFailure(entry);
}

function openingShape(entry: LedgerEntry): boolean {
  return isSource(entry.from, "FOUNDATION") && isAccount(entry.to) && entry.obligation === null;
}

function productionShape(entry: LedgerEntry): boolean {
  return isSource(entry.from, "PRODUCTION") && isAccount(entry.to) && entry.obligation === null;
}

function lossShape(entry: LedgerEntry): boolean {
  return isAccount(entry.from) && isSink(entry.to) && entry.obligation === null;
}

function transferShape(entry: LedgerEntry): boolean {
  return isAccount(entry.from) && isAccount(entry.to) && entry.obligation === null;
}

function entryWithoutObligationFailure(entry: LedgerEntry): LedgerError | null {
  if (entry.allocation) return invalidLedger("entries", { index: entry.id });
  let matches = true;
  if (entry.kind === "OPENING") matches = openingShape(entry);
  else if (entry.kind === "PRODUCTION") matches = productionShape(entry);
  else if (entry.kind === "LOSS") matches = lossShape(entry);
  else if (entry.kind === "TRANSFER") matches = transferShape(entry);
  return matches ? null : invalidLedger("entries", { index: entry.id });
}

function loanMatches(entry: LedgerEntry, obligation: LedgerObligation) {
  return (
    accountOf(entry.from) === obligation.creditor &&
    accountOf(entry.to) === obligation.debtor &&
    entry.amount === obligation.principal &&
    entry.instant === obligation.openedAt
  );
}

function obligationEntryFailure(
  entry: LedgerEntry,
  obligation: LedgerObligation,
): LedgerError | null {
  if (entry.resource !== obligation.resource) return invalidLedger("entries", { index: entry.id });
  if (entry.kind === "LOAN")
    return loanMatches(entry, obligation) ? null : invalidLedger("entries", { index: entry.id });
  const release = entry.kind === "FORGIVENESS";
  const matches =
    accountOf(entry.from) === (release ? obligation.creditor : obligation.debtor) &&
    accountOf(entry.to) === (release ? obligation.debtor : obligation.creditor) &&
    entry.instant >= obligation.openedAt;
  return matches ? null : invalidLedger("entries", { index: entry.id });
}

function entryKindFailure(ledger: VillageLedger, entry: LedgerEntry): LedgerError | null {
  if (
    entry.kind !== "LOAN" &&
    entry.kind !== "PAYMENT" &&
    entry.kind !== "CHARGE" &&
    entry.kind !== "FORGIVENESS"
  ) {
    return entryWithoutObligationFailure(entry);
  }
  if (entry.obligation === null) return invalidLedger("entries", { index: entry.id });
  const obligation = ledger.obligations.find((item) => item.id === entry.obligation);
  if (obligation === undefined) return invalidLedger("entries", { index: entry.id });
  return obligationEntryFailure(entry, obligation);
}

function applyEntryToRunning(running: Map<string, number>, entry: LedgerEntry): LedgerError | null {
  const from = accountOf(entry.from);
  if (from !== null) {
    const key = pairKey(from, entry.resource);
    const available = running.get(key) ?? 0;
    const next = available - entry.amount;
    if (next < 0) {
      return invalidLedger("entries", {
        index: entry.id,
        account: from,
        resource: entry.resource,
        required: entry.amount,
        available,
      });
    }
    if (next === 0) running.delete(key);
    else running.set(key, next);
  }
  const to = accountOf(entry.to);
  if (to !== null) {
    const key = pairKey(to, entry.resource);
    const available = running.get(key) ?? 0;
    const next = available + entry.amount;
    if (!Number.isSafeInteger(next)) {
      return invalidLedger("entries", {
        index: entry.id,
        account: to,
        resource: entry.resource,
        required: entry.amount,
        available,
      });
    }
    running.set(key, next);
  }
  return null;
}

function entriesBalanceFailure(ledger: VillageLedger): LedgerError | null {
  const running = new Map<string, number>();
  for (const entry of ledger.entries) {
    if (entry.kind === "CHARGE" || entry.kind === "FORGIVENESS") continue;
    const failure = applyEntryToRunning(running, entry);
    if (failure !== null) return failure;
  }
  const actual = new Map<string, number>();
  for (const balance of ledger.balances) {
    actual.set(pairKey(balance.account, balance.resource), balance.amount);
  }
  if (actual.size !== running.size) return invalidLedger("balances");
  for (const [key, amount] of actual) {
    if (running.get(key) !== amount) return invalidLedger("balances");
  }
  return null;
}

// The nominal journal starts with one disbursement. A closed debt cannot be reopened.
function replayDebt(linked: readonly LedgerEntry[]): number | null {
  const [loan, ...rest] = linked;
  if (loan?.kind !== "LOAN") return null;
  let balance = loan.amount;
  let at = loan.instant;
  for (const entry of rest) {
    if (balance === 0 || entry.instant < at || entry.kind === "LOAN") return null;
    balance += entry.kind === "CHARGE" ? entry.amount : -entry.amount;
    if (!isNonNegativeLedgerInt(balance)) return null;
    at = entry.instant;
  }
  return balance;
}

function obligationClosureFailure(ledger: VillageLedger): LedgerError | null {
  const pledged = new Set<number>();
  for (const obligation of ledger.obligations) {
    const linked = ledger.entries.filter((entry) => entry.obligation === obligation.id);
    if (
      replayDebt(linked) !== obligation.outstanding ||
      !validCreditJournal(ledger, obligation, linked, pledged)
    ) {
      return invalidLedger("obligations", { obligation: obligation.id });
    }
  }
  return null;
}

function entriesFailure(ledger: VillageLedger): LedgerError | null {
  if (!isLedgerInt(ledger.nextEntry) || ledger.nextEntry !== ledger.entries.length) {
    return invalidLedger("entries");
  }
  for (const [index, entry] of ledger.entries.entries()) {
    const failure = entryHeaderFailure(ledger, entry, index) ?? entryKindFailure(ledger, entry);
    if (failure !== null) return failure;
  }
  return entriesBalanceFailure(ledger) ?? obligationClosureFailure(ledger);
}

/** Checks obligations, entries, closure and receipts in that order. */
export function checkLedgerRecords(ledger: VillageLedger): LedgerError | null {
  return obligationsFailure(ledger) ?? entriesFailure(ledger) ?? receiptsFailure(ledger);
}
