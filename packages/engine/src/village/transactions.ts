/**
 * Pure transaction reducer of a village instant (village.md §3.4 and §4.2,
 * ADR 0037, TEM-04). Phases run in the declared order: close finished
 * intervals and release their reservations, apply shocks, settle valid
 * contracts, assess overdue contracts, freeze the reading, collect intentions
 * and arbitrate the components of requests that share a resource or a balance.
 * Every operation has an idempotent identifier and a content hash, every
 * applied effect enters the causal registry, and any structural failure
 * publishes nothing: the previous closed state stays intact.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { compareDrawAddresses } from "./draws.ts";
import {
  addReceipt,
  draftFromState,
  isArrayValue,
  sortReceipts,
  stateFromDraft,
  transactionFailure,
  type NormalizedContract,
  type NormalizedEntry,
  type NormalizedIntention,
  type NormalizedShock,
  type TransactionWork,
} from "./transaction-core.ts";
import { checkCauses, classifyEntries, normalizeEntries } from "./transaction-entries.ts";
import {
  applyShocks,
  assessOverdue,
  releaseFinishedIntervals,
  settleContracts,
} from "./transaction-phases.ts";
import { runClaims } from "./transaction-claims.ts";
import type { Instant } from "./calendar.ts";
import {
  TRANSACTION_INT_MAX,
  type TransactionBalance,
  type TransactionError,
  type TransactionFoundation,
  type TransactionInput,
  type TransactionOutcome,
  type TransactionReceipt,
  type TransactionResource,
  type TransactionState,
} from "./transaction-types.ts";

export {
  TRANSACTION_INT_MAX,
  TRANSACTION_TIE_BREAK_CAUSE,
  TRANSACTION_TIE_BREAK_PURPOSE,
  type AccountId,
  type EffectId,
  type OperationId,
  type ReservationId,
  type ReserveLine,
  type ResourceId,
  type TransactionBalance,
  type TransactionConflict,
  type TransactionContract,
  type TransactionEffect,
  type TransactionEffectHeader,
  type TransactionEntryKind,
  type TransactionError,
  type TransactionErrorCode,
  type TransactionFoundation,
  type TransactionInput,
  type TransactionIntention,
  type TransactionLine,
  type TransactionOutcome,
  type TransactionReceipt,
  type TransactionReceiptStatus,
  type TransactionReservation,
  type TransactionResource,
  type TransactionShock,
  type TransactionState,
  type TransferLine,
} from "./transaction-types.ts";

function validU32(value: number): boolean {
  return Number.isSafeInteger(value) && value >= 0 && value <= TRANSACTION_INT_MAX;
}

function validBalance(value: TransactionBalance): boolean {
  return validU32(value.account) && Number.isSafeInteger(value.amount) && value.amount >= 0;
}

function validResource(value: TransactionResource): boolean {
  return validU32(value.resource) && Number.isSafeInteger(value.capacity) && value.capacity >= 1;
}

function hasDuplicates(values: readonly number[]): boolean {
  return new Set(values).size !== values.length;
}

function headerError(foundation: TransactionFoundation): TransactionError | null {
  if (!validU32(foundation.instant)) {
    return transactionFailure("INVALID_FOUNDATION", { field: "instant" });
  }
  if (!validU32(foundation.drawKey.low) || !validU32(foundation.drawKey.high)) {
    return transactionFailure("INVALID_FOUNDATION", { field: "drawKey" });
  }
  return null;
}

function balancesError(balances: readonly TransactionBalance[]): TransactionError | null {
  if (!isArrayValue(balances) || balances.some((entry) => !validBalance(entry))) {
    return transactionFailure("INVALID_FOUNDATION", { field: "balances" });
  }
  if (hasDuplicates(balances.map((entry) => entry.account))) {
    return transactionFailure("INVALID_FOUNDATION", { field: "balances" });
  }
  return null;
}

function resourcesError(resources: readonly TransactionResource[]): TransactionError | null {
  if (!isArrayValue(resources) || resources.some((entry) => !validResource(entry))) {
    return transactionFailure("INVALID_FOUNDATION", { field: "resources" });
  }
  if (hasDuplicates(resources.map((entry) => entry.resource))) {
    return transactionFailure("INVALID_FOUNDATION", { field: "resources" });
  }
  return null;
}

function validateFoundation(foundation: TransactionFoundation): TransactionError | null {
  return (
    headerError(foundation) ??
    balancesError(foundation.balances) ??
    resourcesError(foundation.resources)
  );
}

function compareAccounts(first: TransactionBalance, second: TransactionBalance): number {
  return first.account === second.account ? 0 : first.account < second.account ? -1 : 1;
}

function compareResources(first: TransactionResource, second: TransactionResource): number {
  return first.resource === second.resource ? 0 : first.resource < second.resource ? -1 : 1;
}

/**
 * Opens the transaction state of a campaign from its validated foundation.
 * Balances stay non-negative and resource capacities positive; all collections
 * are ordered by their stable ids.
 */
export function createTransactionState(
  foundation: TransactionFoundation,
): Result<TransactionState, TransactionError> {
  const invalid = validateFoundation(foundation);
  if (invalid !== null) return err(invalid);
  return ok({
    instant: foundation.instant,
    drawKey: { low: foundation.drawKey.low, high: foundation.drawKey.high },
    balances: [...foundation.balances]
      .map((entry) => ({ account: entry.account, amount: entry.amount }))
      .sort(compareAccounts),
    resources: [...foundation.resources]
      .map((entry) => ({ resource: entry.resource, capacity: entry.capacity }))
      .sort(compareResources),
    reservations: [],
    nextReservation: 0,
    draws: { receipts: [] },
    receipts: [],
    effects: [],
    nextEffect: 0,
  });
}

interface FreshEntries {
  readonly shocks: readonly NormalizedShock[];
  readonly contracts: readonly NormalizedContract[];
  readonly intentions: readonly NormalizedIntention[];
}

function splitFresh(fresh: readonly NormalizedEntry[]): FreshEntries {
  return {
    shocks: fresh.filter((entry): entry is NormalizedShock => entry.kind === "SHOCK"),
    contracts: fresh.filter((entry): entry is NormalizedContract => entry.kind === "CONTRACT"),
    intentions: fresh.filter((entry): entry is NormalizedIntention => entry.kind === "INTENTION"),
  };
}

interface BoundCounts {
  readonly effects: number;
  readonly reservations: number;
}

function boundCounts(entries: FreshEntries, released: number): BoundCounts {
  let effects = released + entries.shocks.length + entries.contracts.length * 3;
  let reservations = 0;
  for (const entry of entries.intentions) {
    for (const line of entry.lines) {
      effects += line.kind === "TRANSFER" ? 2 : 1;
      if (line.kind === "RESERVE") reservations += 1;
    }
  }
  return { effects, reservations };
}

function boundError(
  state: TransactionState,
  instant: Instant,
  entries: FreshEntries,
): TransactionError | null {
  const released = state.reservations.filter((reservation) => reservation.end <= instant).length;
  const bound = boundCounts(entries, released);
  if (state.nextEffect + bound.effects > TRANSACTION_INT_MAX) {
    return transactionFailure("EFFECT_EXHAUSTED", { instant });
  }
  if (state.nextReservation + bound.reservations > TRANSACTION_INT_MAX) {
    return transactionFailure("RESERVATION_EXHAUSTED", { instant });
  }
  return null;
}

function instantError(state: TransactionState, instant: Instant): TransactionError | null {
  if (!validU32(instant)) return transactionFailure("INVALID_INSTANT", { instant });
  if (instant < state.instant) {
    return transactionFailure("PAST_INSTANT", { instant, closedAt: state.instant });
  }
  return null;
}

function initialReceipts(work: TransactionWork, receipts: readonly TransactionReceipt[]): void {
  for (const receipt of receipts) addReceipt(work, receipt);
}

function shockStep(
  work: TransactionWork,
  entries: FreshEntries,
  instant: Instant,
): TransactionError | null {
  const causes = checkCauses(entries.shocks, work.draft.nextEffect, instant);
  if (causes !== null) return causes;
  return applyShocks(work, entries.shocks);
}

function contractStep(
  work: TransactionWork,
  entries: FreshEntries,
  instant: Instant,
): TransactionError | null {
  const causes = checkCauses(entries.contracts, work.draft.nextEffect, instant);
  if (causes !== null) return causes;
  const settlement = settleContracts(work, entries.contracts);
  if (settlement.error !== null) return settlement.error;
  assessOverdue(work, settlement.overdue);
  return null;
}

function claimStep(
  work: TransactionWork,
  intentions: readonly NormalizedIntention[],
  instant: Instant,
): TransactionError | null {
  const frozen = stateFromDraft(work.draft);
  const causes = checkCauses(intentions, frozen.nextEffect, instant);
  if (causes !== null) return causes;
  return runClaims(work, frozen, intentions);
}

function outcomeOf(state: TransactionState, work: TransactionWork): TransactionOutcome {
  return {
    state: stateFromDraft(work.draft),
    issued: sortReceipts(work.issued),
    replayed: sortReceipts(work.replayed),
    effects: work.draft.effects.slice(state.effects.length),
    draws: [...work.draws].sort((first, second) =>
      compareDrawAddresses(first.address, second.address),
    ),
  };
}

/**
 * Runs one transaction of a village instant. All phases share one private
 * working copy; any expected structural failure returns the diagnostic and the
 * previous state, without publishing receipts, effects, reservations, balances
 * or draws. The returned state is ordered independently of input order.
 */
export function runTransaction(
  state: TransactionState,
  input: TransactionInput,
): Result<TransactionOutcome, TransactionError> {
  const invalid = instantError(state, input.instant);
  if (invalid !== null) return err(invalid);
  const normalized = normalizeEntries(input);
  if (!normalized.ok) return err(normalized.error);
  const classified = classifyEntries(state, normalized.value, input.instant);
  const entries = splitFresh(classified.fresh);
  const bound = boundError(state, input.instant, entries);
  if (bound !== null) return err(bound);
  const draft = draftFromState(state);
  draft.instant = input.instant;
  const work: TransactionWork = {
    draft,
    issued: [],
    replayed: [...classified.replayed],
    draws: [],
  };
  initialReceipts(work, classified.conflictReceipts);
  releaseFinishedIntervals(work);
  const shockError = shockStep(work, entries, input.instant);
  if (shockError !== null) return err(shockError);
  const contractError = contractStep(work, entries, input.instant);
  if (contractError !== null) return err(contractError);
  const claimError = claimStep(work, entries.intentions, input.instant);
  if (claimError !== null) return err(claimError);
  return ok(outcomeOf(state, work));
}
