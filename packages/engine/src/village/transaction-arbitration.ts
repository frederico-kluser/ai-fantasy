/**
 * Eligibility, components, priority order and the named tie-break draw of
 * village claims (village.md §3.4, ADR 0037, TEM-04). Requests sharing a
 * resource or a balance account form one connected component; exact equals
 * receive a Fisher-Yates permutation from a TEM-02 TIE_BREAK draw addressed by
 * the component anchor, the instant and the position inside the component.
 */
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import { claimDraw, drawAddress } from "./draws.ts";
import {
  transactionFailure,
  type NormalizedIntention,
  type TransactionWork,
} from "./transaction-core.ts";
import {
  TRANSACTION_TIE_BREAK_CAUSE,
  TRANSACTION_TIE_BREAK_PURPOSE,
  type AccountId,
  type OperationId,
  type TransactionConflict,
  type TransactionError,
  type TransactionLine,
  type TransactionResource,
  type TransactionState,
} from "./transaction-types.ts";

function lineEligibilityConflict(
  resources: readonly TransactionResource[],
  line: TransactionLine,
  lineIndex: number,
  instant: Instant,
): TransactionConflict | null {
  if (line.kind === "TRANSFER") {
    return line.from === line.to
      ? { code: "SELF_TRANSFER", line: lineIndex, account: line.from }
      : null;
  }
  if (line.start < instant || line.end <= line.start) {
    return { code: "INVALID_INTERVAL", line: lineIndex, resource: line.resource };
  }
  const capacity = resources.find((entry) => entry.resource === line.resource)?.capacity;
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
  return null;
}

/** Checks right, deadline and static line preconditions against the frozen reading. */
export function eligibilityConflict(
  frozen: TransactionState,
  entry: NormalizedIntention,
): TransactionConflict | null {
  if (entry.right === 0) return { code: "NO_RIGHT" };
  if (entry.deadline !== null && entry.deadline < frozen.instant) {
    return { code: "DEADLINE_PASSED", deadline: entry.deadline };
  }
  for (const [lineIndex, line] of entry.lines.entries()) {
    const conflict = lineEligibilityConflict(frozen.resources, line, lineIndex, frozen.instant);
    if (conflict !== null) return conflict;
  }
  return null;
}

function compareOperationId(first: NormalizedIntention, second: NormalizedIntention): number {
  return first.operationId === second.operationId
    ? 0
    : first.operationId < second.operationId
      ? -1
      : 1;
}

function findRoot(parent: readonly number[], index: number): number {
  let root = index;
  while (itemAt(parent, root) !== root) root = itemAt(parent, root);
  return root;
}

function union(parent: number[], first: number, second: number): void {
  const rootFirst = findRoot(parent, first);
  const rootSecond = findRoot(parent, second);
  if (rootFirst === rootSecond) return;
  if (rootFirst < rootSecond) parent[rootSecond] = rootFirst;
  else parent[rootFirst] = rootSecond;
}

function linkAccount(
  parent: number[],
  index: number,
  account: AccountId,
  seen: Map<number, number>,
): void {
  const prior = seen.get(account);
  if (prior === undefined) seen.set(account, index);
  else union(parent, index, prior);
}

function linkEntry(
  parent: number[],
  index: number,
  entry: NormalizedIntention,
  seenResources: Map<number, number>,
  seenAccounts: Map<number, number>,
): void {
  for (const line of entry.lines) {
    if (line.kind === "RESERVE") {
      const prior = seenResources.get(line.resource);
      if (prior === undefined) seenResources.set(line.resource, index);
      else union(parent, index, prior);
      continue;
    }
    linkAccount(parent, index, line.from, seenAccounts);
    linkAccount(parent, index, line.to, seenAccounts);
  }
}

/** One connected component of claims sharing a resource or a balance account. */
export interface ClaimComponent {
  readonly anchor: OperationId;
  readonly entries: readonly NormalizedIntention[];
}

/** Builds the components in ascending anchor order. */
export function buildComponents(
  entries: readonly NormalizedIntention[],
): readonly ClaimComponent[] {
  const sorted = [...entries].sort(compareOperationId);
  const parent = sorted.map((_, index) => index);
  const seenResources = new Map<number, number>();
  const seenAccounts = new Map<number, number>();
  for (const [index, entry] of sorted.entries()) {
    linkEntry(parent, index, entry, seenResources, seenAccounts);
  }
  const groups = new Map<number, NormalizedIntention[]>();
  for (const [index, entry] of sorted.entries()) {
    const root = findRoot(parent, index);
    const group = groups.get(root) ?? [];
    group.push(entry);
    groups.set(root, group);
  }
  return [...groups.values()]
    .map((group) => ({
      anchor: itemAt(group, 0).operationId,
      entries: [...group].sort(compareOperationId),
    }))
    .sort((first, second) => first.anchor - second.anchor);
}

function higherWins(first: number, second: number): number {
  if (first === second) return 0;
  return first > second ? -1 : 1;
}

function earlierDeadline(first: Instant | null, second: Instant | null): number {
  if (first === second) return 0;
  if (first === null) return 1;
  if (second === null) return -1;
  return first < second ? -1 : 1;
}

function compareCriteria(first: NormalizedIntention, second: NormalizedIntention): number {
  return (
    higherWins(first.right, second.right) ||
    higherWins(first.urgency, second.urgency) ||
    earlierDeadline(first.deadline, second.deadline) ||
    higherWins(first.waiting, second.waiting)
  );
}

function compareOrder(first: NormalizedIntention, second: NormalizedIntention): number {
  const criteria = compareCriteria(first, second);
  return criteria === 0 ? compareOperationId(first, second) : criteria;
}

interface DrawCursor {
  position: number;
}

function claimTieBreak(
  work: TransactionWork,
  anchor: OperationId,
  instant: Instant,
  bound: number,
  cursor: DrawCursor,
): Result<number, TransactionError> {
  const address = drawAddress({
    domain: "TIE_BREAK",
    purpose: TRANSACTION_TIE_BREAK_PURPOSE,
    entity: anchor,
    instant,
    cause: TRANSACTION_TIE_BREAK_CAUSE,
    position: cursor.position,
  });
  const claimed = claimDraw({ receipts: work.draft.draws }, work.draft.drawKey, address, {
    kind: "UNIFORM",
    bound,
  });
  if (!claimed.ok) {
    return err(
      transactionFailure("DRAW_ERROR", {
        phase: "ARBITRATE",
        operationId: anchor,
        instant,
        drawError: claimed.error,
      }),
    );
  }
  cursor.position += 1;
  work.draft.draws = [...claimed.value.ledger.receipts];
  if (claimed.value.first) work.draws.push(claimed.value.receipt);
  return ok(claimed.value.receipt.outcome);
}

function drawPermutation(
  group: readonly NormalizedIntention[],
  anchor: OperationId,
  instant: Instant,
  work: TransactionWork,
  cursor: DrawCursor,
): Result<readonly NormalizedIntention[], TransactionError> {
  const result = [...group];
  for (let index = 0; index < result.length - 1; index += 1) {
    const drawn = claimTieBreak(work, anchor, instant, result.length - index, cursor);
    if (!drawn.ok) return drawn;
    const swapIndex = index + drawn.value;
    const current = itemAt(result, index);
    result[index] = itemAt(result, swapIndex);
    result[swapIndex] = current;
  }
  return ok(result);
}

function tieGroupEnd(ordered: readonly NormalizedIntention[], start: number): number {
  let end = start + 1;
  const first = itemAt(ordered, start);
  while (end < ordered.length && compareCriteria(first, itemAt(ordered, end)) === 0) end += 1;
  return end;
}

/** Orders one component by right, urgency, deadline, waiting and the named draw. */
export function orderComponent(
  component: ClaimComponent,
  work: TransactionWork,
  instant: Instant,
): Result<readonly NormalizedIntention[], TransactionError> {
  const ordered = [...component.entries].sort(compareOrder);
  const cursor: DrawCursor = { position: 0 };
  let start = 0;
  while (start < ordered.length) {
    const end = tieGroupEnd(ordered, start);
    if (end - start > 1) {
      const permuted = drawPermutation(
        ordered.slice(start, end),
        component.anchor,
        instant,
        work,
        cursor,
      );
      if (!permuted.ok) return permuted;
      ordered.splice(start, end - start, ...permuted.value);
    }
    start = end;
  }
  return ok(ordered);
}
