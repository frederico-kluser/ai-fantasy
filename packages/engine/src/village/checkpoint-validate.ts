/**
 * Semantic validation helpers of a checkpoint snapshot (ARQ-02): canonical
 * order of agenda, transaction collections and counters, the closed state
 * contract and the archive/log position. Each helper returns the smallest
 * failure or null; no helper mutates the value it checks.
 */
import { compareDrawAddresses } from "./draws.ts";
import { compareScheduleEntries, type ScheduleAgenda } from "./schedule.ts";
import { createVillageAdvanceState } from "./advance.ts";
import type { VillageAdvanceError } from "./advance-types.ts";
import { normalizeCounters } from "./advance-counters.ts";
import {
  VILLAGE_LOG_ORIGIN,
  type VillageArchivePosition,
  type VillageCheckpoint,
  type VillageCheckpointError,
  type VillageLogPosition,
} from "./checkpoint-types.ts";
import {
  checkpointFailure,
  isDigest,
  isSafeNonNegative,
  isUint32,
  sameVillageValue,
} from "./checkpoint-shared.ts";
import type { TransactionState } from "./transaction-types.ts";

function compareNumbers(first: number, second: number): number {
  return first === second ? 0 : first < second ? -1 : 1;
}

function compareStrings(first: string, second: string): number {
  return first === second ? 0 : first < second ? -1 : 1;
}

/** Whether a list is ordered by its comparator with unique nearest elements. */
export function orderedBy<T>(
  items: readonly T[],
  compare: (first: T, second: T) => number,
  allowEqual: boolean,
): boolean {
  for (let index = 1; index < items.length; index += 1) {
    const before = items[index - 1];
    const current = items[index];
    if (before === undefined || current === undefined) return false;
    const order = compare(before, current);
    if (order > 0 || (!allowEqual && order === 0)) return false;
  }
  return true;
}

function agendaFailure(agenda: ScheduleAgenda): VillageCheckpointError | null {
  if (!orderedBy(agenda.entries, compareScheduleEntries, false)) {
    return checkpointFailure("INVALID_CHECKPOINT", { field: "agenda.entries" });
  }
  const eventIds = agenda.entries.map((entry) => entry.eventId as number);
  if (new Set(eventIds).size !== eventIds.length) {
    return checkpointFailure("INVALID_CHECKPOINT", { field: "agenda.entries" });
  }
  const cancelled = agenda.cancelled.map((marker) => marker.eventId as number);
  const sorted = [...cancelled].sort(compareNumbers);
  if (!sameVillageValue(cancelled, sorted) || new Set(cancelled).size !== cancelled.length) {
    return checkpointFailure("INVALID_CHECKPOINT", { field: "agenda.cancelled" });
  }
  if (cancelled.some((eventId) => eventIds.includes(eventId))) {
    return checkpointFailure("INVALID_CHECKPOINT", { field: "agenda.cancelled" });
  }
  return null;
}

type Reservation = TransactionState["reservations"][number];
type Receipt = TransactionState["receipts"][number];
type Effect = TransactionState["effects"][number];
type DrawReceipt = TransactionState["draws"]["receipts"][number];

function compareReservationIds(first: Reservation, second: Reservation): number {
  return compareNumbers(first.id, second.id);
}

function compareReceipts(first: Receipt, second: Receipt): number {
  const idOrder = compareNumbers(first.operationId, second.operationId);
  return idOrder !== 0 ? idOrder : compareStrings(first.contentHash, second.contentHash);
}

function compareEffects(first: Effect, second: Effect): number {
  return compareNumbers(first.id, second.id);
}

function compareDrawReceipts(first: DrawReceipt, second: DrawReceipt): number {
  return compareDrawAddresses(first.address, second.address);
}

function collectionFailure(transaction: TransactionState): VillageCheckpointError | null {
  const checks: readonly (readonly [boolean, string])[] = [
    [
      orderedBy(transaction.balances, (a, b) => compareNumbers(a.account, b.account), false),
      "transaction.balances",
    ],
    [
      orderedBy(transaction.resources, (a, b) => compareNumbers(a.resource, b.resource), false),
      "transaction.resources",
    ],
    [orderedBy(transaction.reservations, compareReservationIds, false), "transaction.reservations"],
    [orderedBy(transaction.draws.receipts, compareDrawReceipts, false), "transaction.draws"],
    [orderedBy(transaction.receipts, compareReceipts, false), "transaction.receipts"],
    [orderedBy(transaction.effects, compareEffects, false), "transaction.effects"],
  ];
  const failed = checks.find(([ok]) => !ok);
  if (failed !== undefined) {
    return checkpointFailure("INVALID_CHECKPOINT", { field: failed[1] });
  }
  const dense = transaction.effects.every((effect, index) => effect.id === index);
  if (!dense || transaction.nextEffect !== transaction.effects.length) {
    return checkpointFailure("INVALID_CHECKPOINT", { field: "transaction.effects" });
  }
  if (transaction.reservations.some((entry) => entry.id >= transaction.nextReservation)) {
    return checkpointFailure("INVALID_CHECKPOINT", { field: "transaction.reservations" });
  }
  return null;
}

/** Maps an advance-state failure to the checkpoint diagnostic, keeping detail. */
export function invalidAdvanceStateFailure(error: VillageAdvanceError): VillageCheckpointError {
  const field = error.code === "INVALID_COUNTER" ? "counters" : (error.field ?? "state");
  const base = checkpointFailure("INVALID_CHECKPOINT", { field, advance: error });
  return error.instant === undefined ? base : { ...base, instant: error.instant };
}

/** Checks the closed state of a checkpoint: clock, agenda, counters and transaction. */
export function checkpointStateFailure(
  checkpoint: VillageCheckpoint,
): VillageCheckpointError | null {
  if (!isUint32(checkpoint.clock)) {
    return checkpointFailure("INVALID_CHECKPOINT", { field: "clock" });
  }
  const counters = normalizeCounters(checkpoint.counters);
  if (!counters.ok) return invalidAdvanceStateFailure(counters.error);
  if (!sameVillageValue(counters.value, checkpoint.counters)) {
    return checkpointFailure("INVALID_CHECKPOINT", { field: "counters" });
  }
  const agenda = agendaFailure(checkpoint.agenda);
  if (agenda !== null) return agenda;
  const created = createVillageAdvanceState({
    instant: checkpoint.clock,
    transaction: checkpoint.transaction,
    agenda: checkpoint.agenda,
    counters: checkpoint.counters,
    paused: checkpoint.paused,
  });
  if (!created.ok) return invalidAdvanceStateFailure(created.error);
  return collectionFailure(checkpoint.transaction);
}

/** Checks the record count and chain root of a log position. */
export function positionFailure(position: VillageLogPosition): VillageCheckpointError | null {
  if (!isSafeNonNegative(position.records)) {
    return checkpointFailure("INVALID_CHECKPOINT", { field: "position.records" });
  }
  if (!isDigest(position.root)) {
    return checkpointFailure("INVALID_CHECKPOINT", { field: "position.root" });
  }
  if (position.records === 0 && position.root !== VILLAGE_LOG_ORIGIN) {
    return checkpointFailure("INVALID_CHECKPOINT", { field: "position.root" });
  }
  return null;
}

/** Checks the dense archive frontier recorded beside a checkpoint. */
export function archivePositionFailure(
  archive: VillageArchivePosition,
): VillageCheckpointError | null {
  if (
    !isSafeNonNegative(archive.nextFact) ||
    !isSafeNonNegative(archive.nextNews) ||
    !isSafeNonNegative(archive.diagnostics)
  ) {
    return checkpointFailure("INVALID_CHECKPOINT", { field: "archive" });
  }
  return null;
}
