/**
 * Opening of the village ledger from the LAR-01 foundation and its opening
 * document (ADR 0043, LAR-04). Accounts belong to existing residents or
 * households; opening balances are recorded as entries whose origin is the
 * foundation, so no unit exists without an origin from the first second.
 */
import { checkVillageFoundation } from "./foundation-check.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import { checkLedgerOpeningShape } from "./ledger-check.ts";
import { ledgerFailure } from "./ledger-shared.ts";
import {
  LEDGER_FORMAT_VERSION,
  type LedgerAccount,
  type LedgerEntry,
  type LedgerEntryId,
  type LedgerError,
  type VillageLedger,
  type VillageLedgerFoundation,
} from "./ledger-types.ts";

function holderExists(foundation: VillageFoundation, account: LedgerAccount): boolean {
  const holder = account.holder;
  if (holder.kind === "RESIDENT") {
    return foundation.identities.residents.some((entry) => entry.id === holder.resident);
  }
  return foundation.identities.households.some((entry) => entry.id === holder.household);
}

function accountsFoundationFailure(
  foundation: VillageFoundation,
  opening: VillageLedgerFoundation,
): LedgerError | null {
  for (const account of opening.accounts) {
    if (!holderExists(foundation, account)) {
      return ledgerFailure("INVALID_LEDGER_FOUNDATION", {
        field: "accounts",
        account: account.account,
      });
    }
  }
  return null;
}

function openingEntries(opening: VillageLedgerFoundation, at: Instant): readonly LedgerEntry[] {
  return opening.balances.map((balance, index) => ({
    id: index as LedgerEntryId,
    instant: at,
    operationId: null,
    line: null,
    kind: "OPENING" as const,
    resource: balance.resource,
    amount: balance.amount,
    from: { kind: "SOURCE" as const, source: "FOUNDATION" as const },
    to: { kind: "ACCOUNT" as const, account: balance.account },
    obligation: null,
  }));
}

/**
 * Opens a ledger from a checked foundation and a canonical opening document.
 * Opening balances enter at instant zero with origin FOUNDATION; accounts must
 * name existing residents or households, and the original foundation stays
 * untouched.
 */
export function createVillageLedger(
  foundation: VillageFoundation,
  opening: VillageLedgerFoundation,
): Result<VillageLedger, LedgerError> {
  const checked = checkVillageFoundation(foundation);
  if (!checked.ok) {
    return err(ledgerFailure("INVALID_LEDGER_FOUNDATION", { field: "foundation" }));
  }
  const shapeFailure = checkLedgerOpeningShape(opening);
  if (shapeFailure !== null) return err(shapeFailure);
  const holderFailure = accountsFoundationFailure(foundation, opening);
  if (holderFailure !== null) return err(holderFailure);
  const at = 0 as Instant;
  const entries = openingEntries(opening, at);
  return ok({
    formatVersion: LEDGER_FORMAT_VERSION,
    calendar: foundation.calendar,
    instant: at,
    accounts: opening.accounts.map((entry) => ({ ...entry, holder: { ...entry.holder } })),
    resources: opening.resources.map((entry) => ({ ...entry })),
    balances: opening.balances.map((entry) => ({ ...entry })),
    reservations: [],
    obligations: [],
    entries: [...entries],
    receipts: [],
    nextEntry: entries.length,
    nextObligation: 0,
    nextReservation: 0,
  });
}
