/** Continuous waiting and one-block commitments over TEM-04 (ADR 0049). */
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { routineQueueSchema, type RoutineClaim, type RoutineSlot } from "./routine-schema.ts";
import type {
  RoutineError,
  RoutineGrant,
  RoutineQueueOutcome,
  RoutineSlotRefusal,
} from "./routine-types.ts";
import {
  createTransactionState,
  runTransaction,
  type AccountId,
  type ResourceId,
  type TransactionIntention,
  type TransactionOutcome,
} from "./transactions.ts";

interface Carry {
  readonly unused: AccountId | null;
  readonly waiting: ReadonlyMap<AccountId, number>;
}

const EMPTY: Carry = { unused: null, waiting: new Map() };

function ineligible(bid: RoutineClaim, carry: Carry): RoutineSlotRefusal["reason"] | null {
  if (!bid.known) return "UNKNOWN";
  if (!bid.allowed) return "NO_RIGHT";
  if (!bid.consented) return "DECLINED";
  if (bid.holder === carry.unused) return "UNUSED_RENEWAL";
  return null;
}

function intention(
  resource: ResourceId,
  slot: RoutineSlot,
  bid: RoutineClaim,
  carry: Carry,
): TransactionIntention {
  return {
    operationId: bid.operationId,
    right: ineligible(bid, carry) === null ? 1 : 0,
    urgency: bid.urgency,
    deadline: bid.deadline,
    waiting: carry.waiting.get(bid.holder) ?? 0,
    cause: null,
    lines: [
      {
        kind: "RESERVE",
        holder: bid.holder,
        resource,
        quantity: 1,
        start: slot.from,
        end: slot.until,
      },
    ],
  };
}

function grantFor(slot: RoutineSlot, tx: TransactionOutcome, carry: Carry): RoutineGrant {
  const holder = tx.state.reservations[0]?.holder ?? null;
  const used = slot.claims.find((bid) => bid.holder === holder)?.used ?? false;
  const refused: RoutineSlotRefusal[] = [];
  const receipts = new Map(tx.issued.map((row) => [row.operationId, row]));
  for (const bid of slot.claims) {
    const conflict = receipts.get(bid.operationId)?.conflict;
    if (conflict === undefined || conflict === null) continue;
    refused.push({ holder: bid.holder, reason: ineligible(bid, carry) ?? conflict.code });
  }
  return {
    from: slot.from,
    until: slot.until,
    holder,
    used,
    refused: refused.sort((a, b) => a.holder - b.holder),
    draws: tx.draws,
  };
}

function nextCarry(grant: RoutineGrant, carry: Carry): Carry {
  const waiting = new Map<AccountId, number>();
  const seconds = grant.until - grant.from;
  for (const row of grant.refused) {
    if (row.reason !== "SLOT_UNAVAILABLE") continue;
    waiting.set(row.holder, (carry.waiting.get(row.holder) ?? 0) + seconds);
  }
  return { unused: grant.used ? null : grant.holder, waiting };
}

/**
 * Replays the claims on one exclusive resource, releasing the previous
 * reservation at its end. Only a continuously eligible loser earns waiting
 * priority. The winner's actual use affects the next block, never the draw
 * that selected them. A different facility has its own queue.
 */
export function runRoutineQueue(raw: unknown): Result<RoutineQueueOutcome, RoutineError> {
  const parsed = routineQueueSchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_QUEUE" });
  const { slots, resource, drawKey } = parsed.data;
  const opening = createTransactionState({
    instant: itemAt(slots, 0).from,
    drawKey,
    balances: [],
    resources: [{ resource, capacity: 1 }],
  });
  if (!opening.ok) return err({ code: "INVALID_QUEUE" });
  const grants: RoutineGrant[] = [];
  let state = opening.value;
  let carry = EMPTY;
  for (const slot of slots) {
    if (grants.at(-1)?.until !== slot.from) carry = EMPTY;
    const intentions = slot.claims.map((bid) => intention(resource, slot, bid, carry));
    const tx = runTransaction(state, { instant: slot.from, intentions });
    if (!tx.ok) return err({ code: "INVALID_QUEUE" });
    const grant = grantFor(slot, tx.value, carry);
    grants.push(grant);
    carry = nextCarry(grant, carry);
    state = tx.value.state;
  }
  return ok({ slots: grants, state });
}
