/**
 * Atomic application of one whole intention (village.md §4.2, ADR 0037,
 * TEM-04). A candidate draft receives every line in order; the first line
 * whose precondition fails discards the candidate, so a refused request leaves
 * no balance, reservation, effect, receipt or draw of its own behind.
 */
import type { Instant } from "./calendar.ts";
import {
  addReceipt,
  balanceOfDraft,
  capacityOfDraft,
  chainCauses,
  cloneDraft,
  emitBalanceEffect,
  emitReserveEffect,
  setDraftBalance,
  type NormalizedIntention,
  type TransactionDraft,
  type TransactionWork,
} from "./transaction-core.ts";
import type {
  EffectId,
  OperationId,
  ReservationId,
  ReserveLine,
  TransactionConflict,
  TransactionReceipt,
  TransactionReservation,
  TransferLine,
} from "./transaction-types.ts";

/** Receipt of an intention refused by an expected conflict. */
export function refusedReceipt(
  entry: NormalizedIntention,
  conflict: TransactionConflict,
  instant: Instant,
): TransactionReceipt {
  return {
    operationId: entry.operationId,
    contentHash: entry.contentHash,
    kind: "INTENTION",
    status: "REFUSED",
    instant,
    effects: [],
    conflict,
  };
}

interface ApplyContext {
  readonly draft: TransactionDraft;
  readonly operationId: OperationId;
  readonly cause: EffectId | null;
  readonly effectIds: EffectId[];
  lineIndex: number;
  previous: EffectId | null;
}

function recordEffect(context: ApplyContext, effectId: EffectId): void {
  context.previous = effectId;
  context.effectIds.push(effectId);
}

function balanceConflict(context: ApplyContext, line: TransferLine): TransactionConflict | null {
  const available = balanceOfDraft(context.draft, line.from);
  if (available < line.amount) {
    return {
      code: "INSUFFICIENT_BALANCE",
      line: context.lineIndex,
      account: line.from,
      required: line.amount,
      available,
    };
  }
  const credit = balanceOfDraft(context.draft, line.to);
  if (!Number.isSafeInteger(credit + line.amount)) {
    return {
      code: "AMOUNT_OVERFLOW",
      line: context.lineIndex,
      account: line.to,
      required: line.amount,
      available: credit,
    };
  }
  return null;
}

function applyTransferLine(context: ApplyContext, line: TransferLine): TransactionConflict | null {
  const conflict = balanceConflict(context, line);
  if (conflict !== null) return conflict;
  const draft = context.draft;
  const available = balanceOfDraft(draft, line.from);
  const credit = balanceOfDraft(draft, line.to);
  const debit = emitBalanceEffect(
    draft,
    {
      phase: "ARBITRATE",
      operationId: context.operationId,
      line: context.lineIndex,
      causes: chainCauses(context.previous, context.cause),
    },
    line.from,
    -line.amount,
  );
  recordEffect(context, debit.id);
  setDraftBalance(draft, line.from, available - line.amount);
  const creditEffect = emitBalanceEffect(
    draft,
    {
      phase: "ARBITRATE",
      operationId: context.operationId,
      line: context.lineIndex,
      causes: chainCauses(context.previous, null),
    },
    line.to,
    line.amount,
  );
  recordEffect(context, creditEffect.id);
  setDraftBalance(draft, line.to, credit + line.amount);
  return null;
}

interface UsageSnapshot {
  readonly usage: number;
  readonly newest: TransactionReservation | null;
}

function usageAt(
  reservations: readonly TransactionReservation[],
  resource: number,
  at: Instant,
): UsageSnapshot {
  let usage = 0;
  let newest: TransactionReservation | null = null;
  for (const reservation of reservations) {
    if (reservation.resource !== resource) continue;
    if (reservation.start > at || at >= reservation.end) continue;
    usage += reservation.quantity;
    if (newest === null || reservation.id > newest.id) newest = reservation;
  }
  return { usage, newest };
}

function overlapPoints(
  reservations: readonly TransactionReservation[],
  line: ReserveLine,
): Instant[] {
  const points = [line.start];
  for (const reservation of reservations) {
    if (reservation.resource !== line.resource) continue;
    if (reservation.start >= line.end || reservation.end <= line.start) continue;
    if (reservation.start > line.start) points.push(reservation.start);
  }
  return points.sort((first, second) => (first < second ? -1 : first > second ? 1 : 0));
}

function capacityConflict(
  draft: TransactionDraft,
  line: ReserveLine,
  capacity: number,
  lineIndex: number,
): TransactionConflict | null {
  for (const point of overlapPoints(draft.reservations, line)) {
    const snapshot = usageAt(draft.reservations, line.resource, point);
    if (snapshot.usage + line.quantity <= capacity) continue;
    return {
      code: "SLOT_UNAVAILABLE",
      line: lineIndex,
      resource: line.resource,
      required: line.quantity,
      available: capacity - snapshot.usage,
      blockingReservation: snapshot.newest?.id ?? null,
      blockingOperation: snapshot.newest?.operationId ?? null,
    };
  }
  return null;
}

function reserveConflict(
  draft: TransactionDraft,
  line: ReserveLine,
  lineIndex: number,
): TransactionConflict | null {
  if (line.start < draft.instant || line.end <= line.start) {
    return { code: "INVALID_INTERVAL", line: lineIndex, resource: line.resource };
  }
  const capacity = capacityOfDraft(draft, line.resource);
  if (capacity === undefined) {
    return { code: "UNKNOWN_RESOURCE", line: lineIndex, resource: line.resource };
  }
  if (line.quantity > capacity) {
    return {
      code: "SLOT_UNAVAILABLE",
      line: lineIndex,
      resource: line.resource,
      required: line.quantity,
      available: capacity,
      blockingReservation: null,
      blockingOperation: null,
    };
  }
  return capacityConflict(draft, line, capacity, lineIndex);
}

function applyReserveLine(context: ApplyContext, line: ReserveLine): TransactionConflict | null {
  const conflict = reserveConflict(context.draft, line, context.lineIndex);
  if (conflict !== null) return conflict;
  const draft = context.draft;
  // The counter bound was checked before the phase; the reservation id fits u32.
  const reservationId = draft.nextReservation as ReservationId;
  const effect = emitReserveEffect(
    draft,
    {
      phase: "ARBITRATE",
      operationId: context.operationId,
      line: context.lineIndex,
      causes: chainCauses(context.previous, context.cause),
    },
    {
      resource: line.resource,
      holder: line.holder,
      quantity: line.quantity,
      start: line.start,
      end: line.end,
      reservation: reservationId,
    },
  );
  recordEffect(context, effect.id);
  draft.nextReservation += 1;
  draft.reservations.push({
    id: reservationId,
    resource: line.resource,
    holder: line.holder,
    quantity: line.quantity,
    start: line.start,
    end: line.end,
    operationId: context.operationId,
    line: context.lineIndex,
    createdBy: effect.id,
  });
  return null;
}

type IntentionApplication =
  | {
      readonly applied: true;
      readonly draft: TransactionDraft;
      readonly effectIds: readonly EffectId[];
    }
  | { readonly applied: false; readonly conflict: TransactionConflict };

function tryApplyIntention(
  draft: TransactionDraft,
  entry: NormalizedIntention,
): IntentionApplication {
  const candidate = cloneDraft(draft);
  const context: ApplyContext = {
    draft: candidate,
    operationId: entry.operationId,
    cause: entry.cause,
    effectIds: [],
    lineIndex: 0,
    previous: null,
  };
  for (const [lineIndex, line] of entry.lines.entries()) {
    context.lineIndex = lineIndex;
    const conflict =
      line.kind === "TRANSFER" ? applyTransferLine(context, line) : applyReserveLine(context, line);
    if (conflict !== null) return { applied: false, conflict };
  }
  return { applied: true, draft: candidate, effectIds: context.effectIds };
}

/** Applies the ordered claims of one component, refusing whole requests atomically. */
export function applyOrdered(work: TransactionWork, ordered: readonly NormalizedIntention[]): void {
  for (const entry of ordered) {
    const application = tryApplyIntention(work.draft, entry);
    if (!application.applied) {
      addReceipt(work, refusedReceipt(entry, application.conflict, work.draft.instant));
      continue;
    }
    work.draft = application.draft;
    addReceipt(work, {
      operationId: entry.operationId,
      contentHash: entry.contentHash,
      kind: "INTENTION",
      status: "APPLIED",
      instant: work.draft.instant,
      effects: application.effectIds,
      conflict: null,
    });
  }
}
