/**
 * Semantic validation of the village ledger opening and of the basic
 * collections of a closed ledger (ADR 0043, LAR-04). Accounts, resources,
 * balances and reservations must be canonical, reference existing records and
 * keep every reservation inside its account balance. The obligation, entry and
 * receipt closure is checked in `ledger-check-records.ts`.
 */
import { checkCalendarSet } from "./calendar-check.ts";
import { err, ok, type Result } from "../domain/result.ts";
import {
  LEDGER_RESOURCE_KINDS,
  type LedgerAccount,
  type LedgerBalance,
  type LedgerError,
  type LedgerErrorCode,
  type LedgerHolder,
  type LedgerResource,
  type VillageLedger,
  type VillageLedgerFoundation,
} from "./ledger-types.ts";
import { checkLedgerRecords } from "./ledger-check-records.ts";
import {
  balanceAmountOf,
  compareLedgerBalances,
  isLedgerInt,
  isPositiveLedgerAmount,
  ledgerAccountExists,
  ledgerFailure,
  ledgerResourceExists,
} from "./ledger-shared.ts";

function holderFailure(holder: LedgerHolder, code: LedgerErrorCode): LedgerError | null {
  const id = holder.kind === "RESIDENT" ? holder.resident : holder.household;
  return isLedgerInt(id) ? null : ledgerFailure(code, { field: "accounts" });
}

function accountsFailure(
  accounts: readonly LedgerAccount[],
  code: LedgerErrorCode,
): LedgerError | null {
  let previous = -1;
  for (const entry of accounts) {
    if (!isLedgerInt(entry.account) || entry.account <= previous) {
      return ledgerFailure(code, { field: "accounts", account: entry.account });
    }
    const failure = holderFailure(entry.holder, code);
    if (failure !== null) return failure;
    previous = entry.account;
  }
  return null;
}

function resourcesFailure(
  resources: readonly LedgerResource[],
  code: LedgerErrorCode,
): LedgerError | null {
  let previous = -1;
  for (const entry of resources) {
    if (!isLedgerInt(entry.resource) || entry.resource <= previous) {
      return ledgerFailure(code, { field: "resources", resource: entry.resource });
    }
    if (!LEDGER_RESOURCE_KINDS.includes(entry.kind)) {
      return ledgerFailure(code, { field: "resources", resource: entry.resource });
    }
    previous = entry.resource;
  }
  return null;
}

function balanceFailure(
  entry: LedgerBalance,
  accounts: readonly LedgerAccount[],
  resources: readonly LedgerResource[],
  code: LedgerErrorCode,
): LedgerError | null {
  if (!isPositiveLedgerAmount(entry.amount)) {
    return ledgerFailure(code, {
      field: "balances",
      account: entry.account,
      resource: entry.resource,
    });
  }
  if (!ledgerAccountExists(accounts, entry.account)) {
    return ledgerFailure(code, {
      field: "balances",
      account: entry.account,
      resource: entry.resource,
    });
  }
  if (!ledgerResourceExists(resources, entry.resource)) {
    return ledgerFailure(code, {
      field: "balances",
      account: entry.account,
      resource: entry.resource,
    });
  }
  return null;
}

function balancesFailure(
  balances: readonly LedgerBalance[],
  accounts: readonly LedgerAccount[],
  resources: readonly LedgerResource[],
  code: LedgerErrorCode,
): LedgerError | null {
  let previous: LedgerBalance | null = null;
  for (const entry of balances) {
    if (previous !== null && compareLedgerBalances(previous, entry) >= 0) {
      return ledgerFailure(code, {
        field: "balances",
        account: entry.account,
        resource: entry.resource,
      });
    }
    const failure = balanceFailure(entry, accounts, resources, code);
    if (failure !== null) return failure;
    previous = entry;
  }
  return null;
}

function reservationsFailure(ledger: VillageLedger): LedgerError | null {
  let previous = -1;
  for (const entry of ledger.reservations) {
    if (!isLedgerInt(entry.id) || entry.id <= previous) {
      return ledgerFailure("INVALID_LEDGER", { field: "reservations", reservation: entry.id });
    }
    if (
      !ledgerAccountExists(ledger.accounts, entry.account) ||
      !ledgerResourceExists(ledger.resources, entry.resource) ||
      !isPositiveLedgerAmount(entry.quantity) ||
      !isLedgerInt(entry.operationId)
    ) {
      return ledgerFailure("INVALID_LEDGER", {
        field: "reservations",
        reservation: entry.id,
        account: entry.account,
        resource: entry.resource,
      });
    }
    previous = entry.id;
  }
  return null;
}

function reservedCapacityFailure(ledger: VillageLedger): LedgerError | null {
  for (const balance of ledger.balances) {
    const reserved = ledger.reservations
      .filter((entry) => entry.account === balance.account && entry.resource === balance.resource)
      .reduce((sum, entry) => sum + entry.quantity, 0);
    if (reserved > balance.amount) {
      return ledgerFailure("INVALID_LEDGER", {
        field: "reservations",
        account: balance.account,
        resource: balance.resource,
        available: balance.amount,
        required: reserved,
      });
    }
  }
  for (const reservation of ledger.reservations) {
    const balance = balanceAmountOf(ledger.balances, reservation.account, reservation.resource);
    if (balance < reservation.quantity) {
      return ledgerFailure("INVALID_LEDGER", {
        field: "reservations",
        account: reservation.account,
        resource: reservation.resource,
        reservation: reservation.id,
      });
    }
  }
  return null;
}

function basicsFailure(ledger: VillageLedger): LedgerError | null {
  if (!isLedgerInt(ledger.instant)) {
    return ledgerFailure("INVALID_LEDGER", { field: "instant" });
  }
  if (!checkCalendarSet(ledger.calendar).ok) {
    return ledgerFailure("INVALID_LEDGER", { field: "calendar" });
  }
  return null;
}

/**
 * Checks the canonical opening document without a foundation: ordering,
 * uniqueness, positive amounts, resource kinds and internal references.
 */
export function checkLedgerOpeningShape(opening: VillageLedgerFoundation): LedgerError | null {
  return (
    accountsFailure(opening.accounts, "INVALID_LEDGER_FOUNDATION") ??
    resourcesFailure(opening.resources, "INVALID_LEDGER_FOUNDATION") ??
    balancesFailure(
      opening.balances,
      opening.accounts,
      opening.resources,
      "INVALID_LEDGER_FOUNDATION",
    )
  );
}

/**
 * Checks the whole closed ledger: canonical references, reservations inside
 * their balance, obligations with TEM-01 deadlines, journal closure by account
 * and resource, obligation closure and operation-keyed receipts.
 */
export function checkVillageLedger(ledger: VillageLedger): Result<VillageLedger, LedgerError> {
  const failure =
    basicsFailure(ledger) ??
    accountsFailure(ledger.accounts, "INVALID_LEDGER") ??
    resourcesFailure(ledger.resources, "INVALID_LEDGER") ??
    balancesFailure(ledger.balances, ledger.accounts, ledger.resources, "INVALID_LEDGER") ??
    reservationsFailure(ledger) ??
    reservedCapacityFailure(ledger) ??
    checkLedgerRecords(ledger);
  return failure === null ? ok(ledger) : err(failure);
}
