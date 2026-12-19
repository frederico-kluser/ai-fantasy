/**
 * Internal helpers of the village ledger (ADR 0043, LAR-04): typed failures,
 * integer bounds, canonical comparisons and lookups over ordered collections.
 */
import type {
  LedgerAccount,
  LedgerBalance,
  LedgerReceipt,
  LedgerResource,
} from "./ledger-types.ts";
import type { LedgerError, LedgerErrorCode, LedgerHolder } from "./ledger-types.ts";
import type { AccountId, ResourceId } from "./transaction-types.ts";
import { TRANSACTION_INT_MAX } from "./transaction-types.ts";

/** Builds a structural ledger error value. */
export function ledgerFailure(
  code: LedgerErrorCode,
  extra: Omit<LedgerError, "code"> = {},
): LedgerError {
  return { code, ...extra };
}

/** Builds an INVALID_LEDGER failure naming the broken field. */
export function invalidLedger(
  field: string,
  extra: Omit<LedgerError, "code" | "field"> = {},
): LedgerError {
  return ledgerFailure("INVALID_LEDGER", { field, ...extra });
}

/** Whether a value is a valid identifier or instant of the u32 profile. */
export function isLedgerInt(value: number): boolean {
  return Number.isSafeInteger(value) && value >= 0 && value <= TRANSACTION_INT_MAX;
}

/** Whether a value is a positive safe integer quantity or amount. */
export function isPositiveLedgerAmount(value: number): boolean {
  return Number.isSafeInteger(value) && value >= 1;
}

/** Whether a value is a non-negative safe integer. */
export function isNonNegativeLedgerInt(value: number): boolean {
  return Number.isSafeInteger(value) && value >= 0;
}

/** Compares two integers in ascending order. */
export function compareLedgerNumbers(first: number, second: number): number {
  if (first === second) return 0;
  return first < second ? -1 : 1;
}

/** Canonical balance order: account, then resource. */
export function compareLedgerBalances(first: LedgerBalance, second: LedgerBalance): number {
  return (
    compareLedgerNumbers(first.account, second.account) ||
    compareLedgerNumbers(first.resource, second.resource)
  );
}

/** Canonical receipt order: operation id, then content hash. */
export function compareLedgerReceipts(first: LedgerReceipt, second: LedgerReceipt): number {
  const idOrder = compareLedgerNumbers(first.operationId, second.operationId);
  if (idOrder !== 0) return idOrder;
  if (first.contentHash === second.contentHash) return 0;
  return first.contentHash < second.contentHash ? -1 : 1;
}

/** Whether an account id exists in the ordered account list. */
export function ledgerAccountExists(
  accounts: readonly LedgerAccount[],
  account: AccountId,
): boolean {
  return accounts.some((entry) => entry.account === account);
}

/** Whether a resource id exists in the ordered resource list. */
export function ledgerResourceExists(
  resources: readonly LedgerResource[],
  resource: ResourceId,
): boolean {
  return resources.some((entry) => entry.resource === resource);
}

/** Kind of one declared resource, or undefined when unknown. */
export function ledgerResourceKind(
  resources: readonly LedgerResource[],
  resource: ResourceId,
): LedgerResource["kind"] | undefined {
  return resources.find((entry) => entry.resource === resource)?.kind;
}

/** Whether two holders name the same person or family. */
export function sameLedgerHolder(first: LedgerHolder, second: LedgerHolder): boolean {
  if (first.kind !== second.kind) return false;
  if (first.kind === "RESIDENT" && second.kind === "RESIDENT") {
    return first.resident === second.resident;
  }
  if (first.kind === "HOUSEHOLD" && second.kind === "HOUSEHOLD") {
    return first.household === second.household;
  }
  return false;
}

/** Balance of one account in one resource; an absent entry is zero. */
export function balanceAmountOf(
  balances: readonly LedgerBalance[],
  account: AccountId,
  resource: ResourceId,
): number {
  return (
    balances.find((entry) => entry.account === account && entry.resource === resource)?.amount ?? 0
  );
}
