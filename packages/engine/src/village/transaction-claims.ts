/**
 * Orchestration of COLLECT_INTENTS and ARBITRATE for village transactions
 * (village.md §3.4, ADR 0037, TEM-04). Ineligible intentions receive a refusal
 * receipt from the frozen reading; the remaining ones are grouped into
 * components, ordered and applied as whole requests.
 */
import { addReceipt, type NormalizedIntention, type TransactionWork } from "./transaction-core.ts";
import { buildComponents, eligibilityConflict, orderComponent } from "./transaction-arbitration.ts";
import { applyOrdered, refusedReceipt } from "./transaction-apply.ts";
import type { TransactionError, TransactionState } from "./transaction-types.ts";

/**
 * Filters intentions against the frozen reading, orders each component with a
 * named tie-break draw and applies each whole request atomically, refusing one
 * that lost a precondition at application.
 */
export function runClaims(
  work: TransactionWork,
  frozen: TransactionState,
  intentions: readonly NormalizedIntention[],
): TransactionError | null {
  const eligible: NormalizedIntention[] = [];
  for (const entry of intentions) {
    const conflict = eligibilityConflict(frozen, entry);
    if (conflict === null) {
      eligible.push(entry);
      continue;
    }
    addReceipt(work, refusedReceipt(entry, conflict, frozen.instant));
  }
  for (const component of buildComponents(eligible)) {
    const ordered = orderComponent(component, work, frozen.instant);
    if (!ordered.ok) return ordered.error;
    applyOrdered(work, ordered.value);
  }
  return null;
}
