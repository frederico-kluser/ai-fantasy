/**
 * Operation-key identity, batch ordering and atomic application of village
 * ledger orders (ADR 0043, LAR-04). A repeated operation id and content
 * replays its receipt; different content under the same key becomes a CONFLICT
 * receipt. Orders of one batch are sorted by operation id, apply one by one to
 * a private draft, and a structural failure publishes nothing.
 */
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import { applyLedgerOrder, type LedgerApplyContext } from "./ledger-apply.ts";
import { draftFromLedger, ledgerFromDraft, type LedgerDraft } from "./ledger-draft.ts";
import { normalizeLedgerOrders, type NormalizedLedgerOrder } from "./ledger-normalize.ts";
import {
  compareLedgerNumbers,
  compareLedgerReceipts,
  isLedgerInt,
  ledgerFailure,
} from "./ledger-shared.ts";
import type {
  LedgerConflict,
  LedgerError,
  LedgerInput,
  LedgerOrder,
  LedgerOutcome,
  LedgerReceipt,
  PaymentOrder,
  VillageLedger,
} from "./ledger-types.ts";
import { TRANSACTION_INT_MAX } from "./transaction-types.ts";

interface ClassifiedOrders {
  readonly fresh: readonly NormalizedLedgerOrder[];
  readonly replayed: readonly LedgerReceipt[];
  readonly conflicts: readonly LedgerReceipt[];
}

function conflictReceipt(
  order: NormalizedLedgerOrder,
  existingHash: string | null,
  instant: Instant,
): LedgerReceipt {
  return {
    operationId: order.operationId,
    contentHash: order.contentHash,
    kind: order.kind,
    status: "CONFLICT",
    instant,
    entries: [],
    obligation: null,
    reservation: null,
    conflict: { code: "OPERATION_CONFLICT", existingContentHash: existingHash },
  };
}

function sortReceipts(receipts: readonly LedgerReceipt[]): readonly LedgerReceipt[] {
  return [...receipts].sort(compareLedgerReceipts);
}

function existingHashOf(existing: readonly LedgerReceipt[]): string | null {
  const original = existing.find((receipt) => receipt.status !== "CONFLICT") ?? existing[0];
  return original?.contentHash ?? null;
}

function classifyStored(
  group: ReadonlyMap<string, NormalizedLedgerOrder>,
  existing: readonly LedgerReceipt[],
  instant: Instant,
): ClassifiedOrders {
  const prior = new Map(existing.map((receipt) => [receipt.contentHash, receipt]));
  const existingHash = existingHashOf(existing);
  const replayed: LedgerReceipt[] = [];
  const conflicts: LedgerReceipt[] = [];
  for (const hash of [...group.keys()].sort()) {
    const order = group.get(hash);
    if (order === undefined) continue;
    const receipt = prior.get(hash);
    if (receipt !== undefined) replayed.push(receipt);
    else conflicts.push(conflictReceipt(order, existingHash, instant));
  }
  return { fresh: [], replayed: sortReceipts(replayed), conflicts: sortReceipts(conflicts) };
}

function classifyFresh(
  group: ReadonlyMap<string, NormalizedLedgerOrder>,
  instant: Instant,
): ClassifiedOrders {
  const hashes = [...group.keys()].sort();
  if (hashes.length === 1) {
    const only = group.get(hashes[0] ?? "");
    return { fresh: only === undefined ? [] : [only], replayed: [], conflicts: [] };
  }
  const conflicts: LedgerReceipt[] = [];
  for (const hash of hashes) {
    const order = group.get(hash);
    if (order === undefined) continue;
    const other = hashes.find((candidate) => candidate !== hash) ?? null;
    conflicts.push(conflictReceipt(order, other, instant));
  }
  return { fresh: [], replayed: [], conflicts: sortReceipts(conflicts) };
}

function compareNormalized(first: NormalizedLedgerOrder, second: NormalizedLedgerOrder): number {
  const idOrder = compareLedgerNumbers(first.operationId, second.operationId);
  if (idOrder !== 0) return idOrder;
  if (first.contentHash === second.contentHash) return 0;
  return first.contentHash < second.contentHash ? -1 : 1;
}

function groupOrders(
  orders: readonly NormalizedLedgerOrder[],
): Map<number, Map<string, NormalizedLedgerOrder>> {
  const groups = new Map<number, Map<string, NormalizedLedgerOrder>>();
  for (const order of [...orders].sort(compareNormalized)) {
    const group = groups.get(order.operationId) ?? new Map<string, NormalizedLedgerOrder>();
    if (!group.has(order.contentHash)) group.set(order.contentHash, order);
    groups.set(order.operationId, group);
  }
  return groups;
}

function classifyOrders(
  ledger: VillageLedger,
  orders: readonly NormalizedLedgerOrder[],
  instant: Instant,
): ClassifiedOrders {
  const groups = groupOrders(orders);
  const fresh: NormalizedLedgerOrder[] = [];
  const replayed: LedgerReceipt[] = [];
  const conflicts: LedgerReceipt[] = [];
  for (const id of [...groups.keys()].sort(compareLedgerNumbers)) {
    const group = groups.get(id);
    if (group === undefined) continue;
    const existing = ledger.receipts.filter((receipt) => receipt.operationId === id);
    const result =
      existing.length > 0
        ? classifyStored(group, existing, instant)
        : classifyFresh(group, instant);
    fresh.push(...result.fresh);
    replayed.push(...result.replayed);
    conflicts.push(...result.conflicts);
  }
  return {
    fresh: fresh.sort(compareNormalized),
    replayed: sortReceipts(replayed),
    conflicts: sortReceipts(conflicts),
  };
}

function boundFailure(
  ledger: VillageLedger,
  fresh: readonly NormalizedLedgerOrder[],
  instant: Instant,
): LedgerError | null {
  const entries = fresh.filter(
    (order) => order.kind !== "RESERVE" && order.kind !== "RELEASE",
  ).length;
  const obligations = fresh.filter((order) => order.kind === "LOAN").length;
  const reservations = fresh.filter((order) => order.kind === "RESERVE").length;
  if (ledger.nextEntry + entries > TRANSACTION_INT_MAX) {
    return ledgerFailure("ENTRY_EXHAUSTED", { instant });
  }
  if (ledger.nextObligation + obligations > TRANSACTION_INT_MAX) {
    return ledgerFailure("OBLIGATION_EXHAUSTED", { instant });
  }
  if (ledger.nextReservation + reservations > TRANSACTION_INT_MAX) {
    return ledgerFailure("RESERVATION_EXHAUSTED", { instant });
  }
  return null;
}

function appliedReceipt(
  order: NormalizedLedgerOrder,
  instant: Instant,
  result: Extract<ReturnType<typeof applyLedgerOrder>, { applied: true }>,
): LedgerReceipt {
  return {
    operationId: order.operationId,
    contentHash: order.contentHash,
    kind: order.kind,
    status: "APPLIED",
    instant,
    entries: result.entries,
    obligation: result.obligation,
    reservation: result.reservation,
    conflict: null,
  };
}

function refusedReceipt(
  order: NormalizedLedgerOrder,
  instant: Instant,
  conflict: LedgerConflict,
): LedgerReceipt {
  return {
    operationId: order.operationId,
    contentHash: order.contentHash,
    kind: order.kind,
    status: "REFUSED",
    instant,
    entries: [],
    obligation: null,
    reservation: null,
    conflict,
  };
}

function applyFreshOrders(
  context: LedgerApplyContext,
  orders: readonly NormalizedLedgerOrder[],
  instant: Instant,
  issued: LedgerReceipt[],
): void {
  for (const order of orders) {
    const result = applyLedgerOrder(context, order);
    const receipt = result.applied
      ? appliedReceipt(order, instant, result)
      : refusedReceipt(order, instant, result.conflict);
    context.draft.receipts.push(receipt);
    issued.push(receipt);
  }
}

function addConflicts(draft: LedgerDraft, conflicts: readonly LedgerReceipt[]): void {
  for (const receipt of conflicts) draft.receipts.push(receipt);
}

/**
 * Runs one ledger batch at an instant. Returns the closed ledger, the new and
 * replayed receipts and the new entries; input order never chooses a winner,
 * because fresh orders are applied in ascending operation-id order.
 */
export function runLedgerOrders(
  ledger: VillageLedger,
  input: LedgerInput,
): Result<LedgerOutcome, LedgerError> {
  return resolveLedger(ledger, input, false);
}

/** Internal entry point. Only the contract service can issue an allocated repayment. */
export function postContractPayment(
  ledger: VillageLedger,
  instant: Instant,
  payment: PaymentOrder,
) {
  return resolveLedger(ledger, { instant, orders: [payment] }, true);
}

function protectedOrder(ledger: VillageLedger, order: NormalizedLedgerOrder, managed: boolean) {
  if (order.kind === "PAYMENT")
    return Boolean(ledger.obligations[order.obligation]?.credit) !== managed;
  if (order.kind !== "RELEASE") return false;
  return ledger.obligations.some(
    (row) => row.outstanding > 0 && row.credit?.guarantee?.id === order.reservation,
  );
}

function resolveLedger(
  ledger: VillageLedger,
  input: LedgerInput,
  managed: boolean,
): Result<LedgerOutcome, LedgerError> {
  if (!isLedgerInt(input.instant)) {
    return err(ledgerFailure("INVALID_INSTANT", { instant: input.instant }));
  }
  if (input.instant < ledger.instant) {
    return err(ledgerFailure("PAST_INSTANT", { instant: input.instant, closedAt: ledger.instant }));
  }
  const rawOrders = input.orders ?? [];
  if (!Array.isArray(rawOrders)) {
    return err(ledgerFailure("INVALID_INPUT", { field: "orders" }));
  }
  const normalized = normalizeLedgerOrders(rawOrders as readonly LedgerOrder[]);
  if (!normalized.ok) return err(normalized.error);
  const classified = classifyOrders(ledger, normalized.value, input.instant);
  if (classified.fresh.some((row) => protectedOrder(ledger, row, managed)))
    return err(ledgerFailure("INVALID_INPUT", { field: "credit" }));
  const bound = boundFailure(ledger, classified.fresh, input.instant);
  if (bound !== null) return err(bound);
  const draft = draftFromLedger(ledger);
  draft.instant = input.instant;
  addConflicts(draft, classified.conflicts);
  const issued: LedgerReceipt[] = [...classified.conflicts];
  const context: LedgerApplyContext = {
    calendar: ledger.calendar,
    accounts: ledger.accounts,
    resources: ledger.resources,
    draft,
  };
  applyFreshOrders(context, classified.fresh, input.instant, issued);
  return ok({
    ledger: ledgerFromDraft(ledger, draft),
    issued: sortReceipts(issued),
    replayed: classified.replayed,
    entries: draft.entries.slice(ledger.entries.length),
  });
}
