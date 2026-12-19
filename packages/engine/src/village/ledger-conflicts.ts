/**
 * Shared conflict checks of ledger orders (ADR 0043, LAR-04): existing
 * accounts and resources, source funds with reservations and destination
 * overflow. They read the draft and never mutate it.
 */
import { balanceOfDraft, reservedOfDraft, type LedgerDraft } from "./ledger-draft.ts";
import type { LedgerAccount, LedgerConflict, LedgerResource } from "./ledger-types.ts";
import { ledgerAccountExists, ledgerResourceExists } from "./ledger-shared.ts";
import type { AccountId, ResourceId } from "./transaction-types.ts";

/** Refuses an account absent from the ledger. */
export function accountConflict(
  accounts: readonly LedgerAccount[],
  account: AccountId,
): LedgerConflict | null {
  return ledgerAccountExists(accounts, account) ? null : { code: "UNKNOWN_ACCOUNT", account };
}

/** Refuses a resource absent from the ledger. */
export function resourceConflict(
  resources: readonly LedgerResource[],
  resource: ResourceId,
): LedgerConflict | null {
  return ledgerResourceExists(resources, resource) ? null : { code: "UNKNOWN_RESOURCE", resource };
}

/** Refuses a debit above the balance or above the unreserved quantity. */
export function sourceConflict(
  draft: LedgerDraft,
  account: AccountId,
  resource: ResourceId,
  amount: number,
): LedgerConflict | null {
  const balance = balanceOfDraft(draft, account, resource);
  if (balance < amount) {
    return {
      code: "INSUFFICIENT_BALANCE",
      account,
      resource,
      required: amount,
      available: balance,
    };
  }
  const reserved = reservedOfDraft(draft, account, resource);
  const free = balance - reserved;
  if (free < amount) {
    return {
      code: "INSUFFICIENT_FREE",
      account,
      resource,
      required: amount,
      available: free,
      reserved,
    };
  }
  return null;
}

/** Refuses a credit that would leave the safe integer range. */
export function creditConflict(
  draft: LedgerDraft,
  account: AccountId,
  resource: ResourceId,
  amount: number,
): LedgerConflict | null {
  const balance = balanceOfDraft(draft, account, resource);
  if (!Number.isSafeInteger(balance + amount)) {
    return {
      code: "AMOUNT_OVERFLOW",
      account,
      resource,
      required: amount,
      available: balance,
    };
  }
  return null;
}
