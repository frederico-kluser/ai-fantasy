/**
 * Entry validation, content hashes and idempotent classification of the
 * village transaction reducer (village.md §4.2, ADR 0037, TEM-04). A repeat
 * with the same operation id and content is replayed; different content under
 * the same id becomes a conflict receipt and never applies an effect.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { hashState } from "../session/hash.ts";
import type { Instant } from "./calendar.ts";
import {
  isNonNegativeInt,
  isArrayValue,
  isPositiveAmount,
  isValidTransactionInt,
  sortReceipts,
  transactionFailure,
  type NormalizedContract,
  type NormalizedEntry,
  type NormalizedIntention,
  type NormalizedShock,
} from "./transaction-core.ts";
import type {
  TransactionContract,
  TransactionError,
  TransactionInput,
  TransactionIntention,
  TransactionLine,
  TransactionReceipt,
  ReserveLine,
  TransactionShock,
  TransactionState,
  TransferLine,
} from "./transaction-types.ts";

function invalidInput(index: number, field: string): Result<never, TransactionError> {
  return err(transactionFailure("INVALID_INPUT", { index, field }));
}

function validCause(cause: number | null): boolean {
  return cause === null || isValidTransactionInt(cause);
}

function normalizeReserveLine(
  raw: ReserveLine,
  index: number,
  lineIndex: number,
): Result<TransactionLine, TransactionError> {
  if (!isValidTransactionInt(raw.resource)) {
    return invalidInput(index, `lines.${lineIndex}.resource`);
  }
  if (!isValidTransactionInt(raw.holder)) {
    return invalidInput(index, `lines.${lineIndex}.holder`);
  }
  if (!isPositiveAmount(raw.quantity)) {
    return invalidInput(index, `lines.${lineIndex}.quantity`);
  }
  if (!isValidTransactionInt(raw.start)) {
    return invalidInput(index, `lines.${lineIndex}.start`);
  }
  if (!isValidTransactionInt(raw.end)) {
    return invalidInput(index, `lines.${lineIndex}.end`);
  }
  return ok({
    kind: "RESERVE",
    resource: raw.resource,
    holder: raw.holder,
    quantity: raw.quantity,
    start: raw.start,
    end: raw.end,
  });
}

function normalizeTransferLine(
  raw: TransferLine,
  index: number,
  lineIndex: number,
): Result<TransactionLine, TransactionError> {
  if (!isValidTransactionInt(raw.from)) {
    return invalidInput(index, `lines.${lineIndex}.from`);
  }
  if (!isValidTransactionInt(raw.to)) {
    return invalidInput(index, `lines.${lineIndex}.to`);
  }
  if (!isPositiveAmount(raw.amount)) {
    return invalidInput(index, `lines.${lineIndex}.amount`);
  }
  return ok({
    kind: "TRANSFER",
    from: raw.from,
    to: raw.to,
    amount: raw.amount,
  });
}

function normalizeLine(
  raw: TransactionLine,
  index: number,
  lineIndex: number,
): Result<TransactionLine, TransactionError> {
  return raw.kind === "RESERVE"
    ? normalizeReserveLine(raw, index, lineIndex)
    : normalizeTransferLine(raw, index, lineIndex);
}

function normalizeShock(
  raw: TransactionShock,
  index: number,
): Result<NormalizedShock, TransactionError> {
  if (!isValidTransactionInt(raw.operationId)) return invalidInput(index, "operationId");
  if (!isValidTransactionInt(raw.account)) return invalidInput(index, "account");
  if (!Number.isSafeInteger(raw.delta) || raw.delta === 0) return invalidInput(index, "delta");
  if (!validCause(raw.cause)) return invalidInput(index, "cause");
  return ok({
    kind: "SHOCK",
    operationId: raw.operationId,
    contentHash: hashState({
      kind: "SHOCK",
      cause: raw.cause,
      account: raw.account,
      delta: raw.delta,
    }),
    cause: raw.cause,
    account: raw.account,
    delta: raw.delta,
  });
}

function normalizeContract(
  raw: TransactionContract,
  index: number,
): Result<NormalizedContract, TransactionError> {
  if (!isValidTransactionInt(raw.operationId)) return invalidInput(index, "operationId");
  if (!isValidTransactionInt(raw.debtor)) return invalidInput(index, "debtor");
  if (!isValidTransactionInt(raw.creditor)) return invalidInput(index, "creditor");
  if (raw.debtor === raw.creditor) return invalidInput(index, "creditor");
  if (!isPositiveAmount(raw.amount)) return invalidInput(index, "amount");
  if (!validCause(raw.cause)) return invalidInput(index, "cause");
  return ok({
    kind: "CONTRACT",
    operationId: raw.operationId,
    contentHash: hashState({
      kind: "CONTRACT",
      cause: raw.cause,
      debtor: raw.debtor,
      creditor: raw.creditor,
      amount: raw.amount,
    }),
    cause: raw.cause,
    debtor: raw.debtor,
    creditor: raw.creditor,
    amount: raw.amount,
  });
}

function normalizeIntentionLines(
  raw: TransactionIntention,
  index: number,
): Result<TransactionLine[], TransactionError> {
  if (!isArrayValue(raw.lines) || raw.lines.length === 0) return invalidInput(index, "lines");
  const lines: TransactionLine[] = [];
  for (const [lineIndex, rawLine] of raw.lines.entries()) {
    const line = normalizeLine(rawLine, index, lineIndex);
    if (!line.ok) return line;
    lines.push(line.value);
  }
  return ok(lines);
}

function normalizeIntention(
  raw: TransactionIntention,
  index: number,
): Result<NormalizedIntention, TransactionError> {
  if (!isValidTransactionInt(raw.operationId)) return invalidInput(index, "operationId");
  if (!isNonNegativeInt(raw.right)) return invalidInput(index, "right");
  if (!isNonNegativeInt(raw.urgency)) return invalidInput(index, "urgency");
  if (!isNonNegativeInt(raw.waiting)) return invalidInput(index, "waiting");
  if (raw.deadline !== null && !isValidTransactionInt(raw.deadline)) {
    return invalidInput(index, "deadline");
  }
  if (!validCause(raw.cause)) return invalidInput(index, "cause");
  const lines = normalizeIntentionLines(raw, index);
  if (!lines.ok) return lines;
  return ok({
    kind: "INTENTION",
    operationId: raw.operationId,
    contentHash: hashState({
      kind: "INTENTION",
      cause: raw.cause,
      right: raw.right,
      urgency: raw.urgency,
      deadline: raw.deadline,
      waiting: raw.waiting,
      lines: lines.value,
    }),
    cause: raw.cause,
    right: raw.right,
    urgency: raw.urgency,
    deadline: raw.deadline,
    waiting: raw.waiting,
    lines: lines.value,
  });
}

function collectShocks(
  input: TransactionInput,
  entries: NormalizedEntry[],
): TransactionError | null {
  const shocks = input.shocks ?? [];
  if (!isArrayValue(shocks)) return transactionFailure("INVALID_INPUT", { field: "shocks" });
  for (const [index, raw] of shocks.entries()) {
    const normalized = normalizeShock(raw, index);
    if (!normalized.ok) return normalized.error;
    entries.push(normalized.value);
  }
  return null;
}

function collectContracts(
  input: TransactionInput,
  entries: NormalizedEntry[],
): TransactionError | null {
  const contracts = input.contracts ?? [];
  if (!isArrayValue(contracts)) return transactionFailure("INVALID_INPUT", { field: "contracts" });
  for (const [index, raw] of contracts.entries()) {
    const normalized = normalizeContract(raw, index);
    if (!normalized.ok) return normalized.error;
    entries.push(normalized.value);
  }
  return null;
}

function collectIntentions(
  input: TransactionInput,
  entries: NormalizedEntry[],
): TransactionError | null {
  const intentions = input.intentions ?? [];
  if (!isArrayValue(intentions)) {
    return transactionFailure("INVALID_INPUT", { field: "intentions" });
  }
  for (const [index, raw] of intentions.entries()) {
    const normalized = normalizeIntention(raw, index);
    if (!normalized.ok) return normalized.error;
    entries.push(normalized.value);
  }
  return null;
}

/** Validates every typed entry and computes its content hash. */
export function normalizeEntries(
  input: TransactionInput,
): Result<readonly NormalizedEntry[], TransactionError> {
  const entries: NormalizedEntry[] = [];
  const shockError = collectShocks(input, entries);
  if (shockError !== null) return err(shockError);
  const contractError = collectContracts(input, entries);
  if (contractError !== null) return err(contractError);
  const intentionError = collectIntentions(input, entries);
  if (intentionError !== null) return err(intentionError);
  return ok(entries);
}

/** Checks that every declared cause belongs to the frozen reading of its phase. */
export function checkCauses(
  entries: readonly NormalizedEntry[],
  limit: number,
  instant: Instant,
): TransactionError | null {
  for (const entry of entries) {
    if (entry.cause === null) continue;
    if (entry.cause >= limit) {
      return transactionFailure("FUTURE_REFERENCE", {
        operationId: entry.operationId,
        cause: entry.cause,
        instant,
      });
    }
  }
  return null;
}

function compareEntries(first: NormalizedEntry, second: NormalizedEntry): number {
  if (first.operationId !== second.operationId)
    return first.operationId < second.operationId ? -1 : 1;
  if (first.contentHash !== second.contentHash)
    return first.contentHash < second.contentHash ? -1 : 1;
  return 0;
}

function compareReceiptHash(first: TransactionReceipt, second: TransactionReceipt): number {
  return first.contentHash === second.contentHash
    ? 0
    : first.contentHash < second.contentHash
      ? -1
      : 1;
}

function groupEntries(
  entries: readonly NormalizedEntry[],
): Map<number, Map<string, NormalizedEntry>> {
  const groups = new Map<number, Map<string, NormalizedEntry>>();
  for (const entry of [...entries].sort(compareEntries)) {
    const group = groups.get(entry.operationId) ?? new Map<string, NormalizedEntry>();
    if (!group.has(entry.contentHash)) group.set(entry.contentHash, entry);
    groups.set(entry.operationId, group);
  }
  return groups;
}

function groupExisting(receipts: readonly TransactionReceipt[]): Map<number, TransactionReceipt[]> {
  const groups = new Map<number, TransactionReceipt[]>();
  for (const receipt of receipts) {
    const group = groups.get(receipt.operationId) ?? [];
    group.push(receipt);
    groups.set(receipt.operationId, group);
  }
  for (const group of groups.values()) group.sort(compareReceiptHash);
  return groups;
}

function conflictReceipt(
  entry: NormalizedEntry,
  existingContentHash: string | null,
  instant: Instant,
): TransactionReceipt {
  return {
    operationId: entry.operationId,
    contentHash: entry.contentHash,
    kind: entry.kind,
    status: "CONFLICT",
    instant,
    effects: [],
    conflict: { code: "OPERATION_CONFLICT", existingContentHash },
  };
}

function preferredExistingHash(existing: readonly TransactionReceipt[]): string | null {
  const original = existing.find((receipt) => receipt.status !== "CONFLICT");
  return (original ?? existing[0])?.contentHash ?? null;
}

interface ClassifiedId {
  readonly fresh: readonly NormalizedEntry[];
  readonly replayed: readonly TransactionReceipt[];
  readonly conflicts: readonly TransactionReceipt[];
}

function classifyStored(
  group: ReadonlyMap<string, NormalizedEntry>,
  existing: readonly TransactionReceipt[],
  instant: Instant,
): ClassifiedId {
  const hashes = [...group.keys()].sort();
  const prior = new Map(existing.map((receipt) => [receipt.contentHash, receipt]));
  const replayed: TransactionReceipt[] = [];
  const conflicts: TransactionReceipt[] = [];
  const existingHash = preferredExistingHash(existing);
  for (const hash of hashes) {
    const entry = group.get(hash);
    if (entry === undefined) continue;
    const receipt = prior.get(hash);
    if (receipt !== undefined) replayed.push(receipt);
    else conflicts.push(conflictReceipt(entry, existingHash, instant));
  }
  return { fresh: [], replayed: sortReceipts(replayed), conflicts: sortReceipts(conflicts) };
}

function classifyFresh(
  group: ReadonlyMap<string, NormalizedEntry>,
  instant: Instant,
): ClassifiedId {
  const hashes = [...group.keys()].sort();
  if (hashes.length === 1) {
    const only = group.get(hashes[0] ?? "");
    return { fresh: only === undefined ? [] : [only], replayed: [], conflicts: [] };
  }
  const conflicts: TransactionReceipt[] = [];
  for (const hash of hashes) {
    const entry = group.get(hash);
    if (entry === undefined) continue;
    const other = hashes.find((candidate) => candidate !== hash) ?? null;
    conflicts.push(conflictReceipt(entry, other, instant));
  }
  return { fresh: [], replayed: [], conflicts: sortReceipts(conflicts) };
}

/** Result of splitting the input into fresh, replayed and conflicting entries. */
export interface ClassifiedEntries {
  readonly fresh: readonly NormalizedEntry[];
  readonly replayed: readonly TransactionReceipt[];
  readonly conflictReceipts: readonly TransactionReceipt[];
}

/**
 * Deduplicates the batch before any phase or draw: an operation id already
 * stored replays its receipt with the same content and conflicts with another
 * content; two different contents for the same unseen id conflict in the batch.
 */
export function classifyEntries(
  state: TransactionState,
  entries: readonly NormalizedEntry[],
  instant: Instant,
): ClassifiedEntries {
  const groups = groupEntries(entries);
  const stored = groupExisting(state.receipts);
  const fresh: NormalizedEntry[] = [];
  const replayed: TransactionReceipt[] = [];
  const conflictReceipts: TransactionReceipt[] = [];
  for (const id of [...groups.keys()].sort((first, second) => first - second)) {
    const group = groups.get(id);
    if (group === undefined) continue;
    const existing = stored.get(id) ?? [];
    const result =
      existing.length > 0
        ? classifyStored(group, existing, instant)
        : classifyFresh(group, instant);
    fresh.push(...result.fresh);
    replayed.push(...result.replayed);
    conflictReceipts.push(...result.conflicts);
  }
  return {
    fresh: fresh.sort(compareEntries),
    replayed: sortReceipts(replayed),
    conflictReceipts: sortReceipts(conflictReceipts),
  };
}
