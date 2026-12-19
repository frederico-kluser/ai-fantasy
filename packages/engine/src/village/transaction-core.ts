/**
 * Internal working values and phase effects of the village transaction
 * reducer (village.md §3.4 and §4.2, ADR 0037, TEM-04). The draft is a private
 * copy of the closed state; every helper returns a value or appends to that
 * copy, and the public reducer publishes it only when the whole transaction
 * succeeds.
 */
import type { Instant } from "./calendar.ts";
import { compareDrawAddresses, type DrawKey, type DrawReceipt } from "./draws.ts";
import type { SchedulePhase } from "./schedule.ts";
import {
  type AccountId,
  type EffectId,
  type OperationId,
  type ReservationId,
  type ResourceId,
  type TransactionBalance,
  type TransactionEffect,
  type TransactionError,
  type TransactionErrorCode,
  type TransactionIntention,
  type TransactionReceipt,
  type TransactionReservation,
  type TransactionResource,
  type TransactionState,
  TRANSACTION_INT_MAX,
} from "./transaction-types.ts";

/** Normalized shock entry with its content hash. */
export interface NormalizedShock {
  readonly kind: "SHOCK";
  readonly operationId: OperationId;
  readonly contentHash: string;
  readonly cause: EffectId | null;
  readonly account: AccountId;
  readonly delta: number;
}

/** Normalized contract entry with its content hash. */
export interface NormalizedContract {
  readonly kind: "CONTRACT";
  readonly operationId: OperationId;
  readonly contentHash: string;
  readonly cause: EffectId | null;
  readonly debtor: AccountId;
  readonly creditor: AccountId;
  readonly amount: number;
}

/** Normalized intention entry with its content hash. */
export interface NormalizedIntention {
  readonly kind: "INTENTION";
  readonly operationId: OperationId;
  readonly contentHash: string;
  readonly cause: EffectId | null;
  readonly right: number;
  readonly urgency: number;
  readonly deadline: Instant | null;
  readonly waiting: number;
  readonly lines: TransactionIntention["lines"];
}

/** One normalized external entry. */
export type NormalizedEntry = NormalizedShock | NormalizedContract | NormalizedIntention;

/** Mutable working copy of a closed state inside one transaction. */
export interface TransactionDraft {
  instant: Instant;
  drawKey: DrawKey;
  balances: TransactionBalance[];
  resources: TransactionResource[];
  reservations: TransactionReservation[];
  nextReservation: number;
  draws: DrawReceipt[];
  receipts: TransactionReceipt[];
  effects: TransactionEffect[];
  nextEffect: number;
}

/** What the reducer accumulates while it resolves one transaction. */
export interface TransactionWork {
  draft: TransactionDraft;
  readonly issued: TransactionReceipt[];
  readonly replayed: TransactionReceipt[];
  readonly draws: DrawReceipt[];
}

/** Fields shared by every causal effect emitted by a helper. */
export interface EffectMeta {
  readonly phase: SchedulePhase;
  readonly operationId: OperationId | null;
  readonly line: number | null;
  readonly causes: readonly EffectId[];
}

/** Fields of a reservation-like causal effect. */
export interface ReservationEffectFields {
  readonly resource: ResourceId;
  readonly holder: AccountId;
  readonly quantity: number;
  readonly start: Instant;
  readonly end: Instant;
  readonly reservation: ReservationId;
}

/** Builds a diagnostic error value without wrapping it in a Result. */
export function transactionFailure(
  code: TransactionErrorCode,
  extra: Omit<TransactionError, "code"> = {},
): TransactionError {
  return { code, ...extra };
}

/** Whether a value is a valid identifier, instant or count in the u32 profile. */
export function isValidTransactionInt(value: number): boolean {
  return Number.isSafeInteger(value) && value >= 0 && value <= TRANSACTION_INT_MAX;
}

/** Whether a value is a positive safe integer amount or quantity. */
export function isPositiveAmount(value: number): boolean {
  return Number.isSafeInteger(value) && value >= 1;
}

/** Whether a value is a valid non-negative safe integer priority or wait. */
export function isNonNegativeInt(value: number): boolean {
  return Number.isSafeInteger(value) && value >= 0;
}

/** Runtime array check that does not narrow a typed value to `any[]`. */
export function isArrayValue(value: unknown): boolean {
  return Array.isArray(value);
}

function compareNumbers(first: number, second: number): number {
  return first === second ? 0 : first < second ? -1 : 1;
}

function compareReceipts(first: TransactionReceipt, second: TransactionReceipt): number {
  const idOrder = compareNumbers(first.operationId, second.operationId);
  if (idOrder !== 0) return idOrder;
  return first.contentHash === second.contentHash
    ? 0
    : first.contentHash < second.contentHash
      ? -1
      : 1;
}

/** A copy of the state's arrays, ready to be changed inside one transaction. */
export function draftFromState(state: TransactionState): TransactionDraft {
  return {
    instant: state.instant,
    drawKey: state.drawKey,
    balances: [...state.balances],
    resources: [...state.resources],
    reservations: [...state.reservations],
    nextReservation: state.nextReservation,
    draws: [...state.draws.receipts],
    receipts: [...state.receipts],
    effects: [...state.effects],
    nextEffect: state.nextEffect,
  };
}

/** A deep-enough copy for trying an operation without touching the draft. */
export function cloneDraft(draft: TransactionDraft): TransactionDraft {
  return {
    instant: draft.instant,
    drawKey: draft.drawKey,
    balances: [...draft.balances],
    resources: [...draft.resources],
    reservations: [...draft.reservations],
    nextReservation: draft.nextReservation,
    draws: [...draft.draws],
    receipts: [...draft.receipts],
    effects: [...draft.effects],
    nextEffect: draft.nextEffect,
  };
}

/** Publishes a draft as a closed state with every collection in canonical order. */
export function stateFromDraft(draft: TransactionDraft): TransactionState {
  return {
    instant: draft.instant,
    drawKey: draft.drawKey,
    balances: [...draft.balances].sort((first, second) =>
      compareNumbers(first.account, second.account),
    ),
    resources: [...draft.resources].sort((first, second) =>
      compareNumbers(first.resource, second.resource),
    ),
    reservations: [...draft.reservations].sort((first, second) =>
      compareNumbers(first.id, second.id),
    ),
    nextReservation: draft.nextReservation,
    draws: {
      receipts: [...draft.draws].sort((first, second) =>
        compareDrawAddresses(first.address, second.address),
      ),
    },
    receipts: [...draft.receipts].sort(compareReceipts),
    effects: [...draft.effects].sort((first, second) => compareNumbers(first.id, second.id)),
    nextEffect: draft.nextEffect,
  };
}

/** Receipts sorted by operation id and content hash. */
export function sortReceipts(
  receipts: readonly TransactionReceipt[],
): readonly TransactionReceipt[] {
  return [...receipts].sort(compareReceipts);
}

/** Adds a receipt to the draft and to the outcome's issued list. */
export function addReceipt(work: TransactionWork, receipt: TransactionReceipt): void {
  work.draft.receipts.push(receipt);
  work.issued.push(receipt);
}

function nextEffectId(draft: TransactionDraft): EffectId {
  // The caller checked the counter bound before the phase; ids stay u32-safe.
  const id = draft.nextEffect as EffectId;
  draft.nextEffect += 1;
  return id;
}

/** Causes of a new effect: the previous effect of the same operation or its declared cause. */
export function chainCauses(
  previous: EffectId | null,
  declared: EffectId | null,
): readonly EffectId[] {
  if (previous !== null) return [previous];
  return declared === null ? [] : [declared];
}

/** Appends a balance effect with the next causal id. */
export function emitBalanceEffect(
  draft: TransactionDraft,
  meta: EffectMeta,
  account: AccountId,
  delta: number,
): TransactionEffect {
  const effect: TransactionEffect = {
    kind: "BALANCE",
    id: nextEffectId(draft),
    instant: draft.instant,
    phase: meta.phase,
    operationId: meta.operationId,
    line: meta.line,
    causes: meta.causes,
    account,
    delta,
  };
  draft.effects.push(effect);
  return effect;
}

/** Appends a reservation creation effect with the next causal id. */
export function emitReserveEffect(
  draft: TransactionDraft,
  meta: EffectMeta,
  fields: ReservationEffectFields,
): TransactionEffect {
  const effect: TransactionEffect = {
    kind: "RESERVE",
    id: nextEffectId(draft),
    instant: draft.instant,
    phase: meta.phase,
    operationId: meta.operationId,
    line: meta.line,
    causes: meta.causes,
    ...fields,
  };
  draft.effects.push(effect);
  return effect;
}

/** Appends a reservation release effect with the next causal id. */
export function emitReleaseEffect(
  draft: TransactionDraft,
  meta: EffectMeta,
  fields: ReservationEffectFields,
): TransactionEffect {
  const effect: TransactionEffect = {
    kind: "RELEASE",
    id: nextEffectId(draft),
    instant: draft.instant,
    phase: meta.phase,
    operationId: meta.operationId,
    line: meta.line,
    causes: meta.causes,
    ...fields,
  };
  draft.effects.push(effect);
  return effect;
}

/** Appends an overdue assessment effect with the next causal id. */
export function emitOverdueEffect(
  draft: TransactionDraft,
  meta: EffectMeta,
  debtor: AccountId,
  creditor: AccountId,
  amount: number,
): TransactionEffect {
  const effect: TransactionEffect = {
    kind: "OVERDUE",
    id: nextEffectId(draft),
    instant: draft.instant,
    phase: meta.phase,
    operationId: meta.operationId,
    line: meta.line,
    causes: meta.causes,
    debtor,
    creditor,
    amount,
  };
  draft.effects.push(effect);
  return effect;
}

/** Balance of an account in the draft; an absent account has zero. */
export function balanceOfDraft(draft: TransactionDraft, account: AccountId): number {
  return draft.balances.find((entry) => entry.account === account)?.amount ?? 0;
}

/** Replaces or appends one balance entry in the draft. */
export function setDraftBalance(draft: TransactionDraft, account: AccountId, amount: number): void {
  const index = draft.balances.findIndex((entry) => entry.account === account);
  if (index === -1) {
    draft.balances.push({ account, amount });
    return;
  }
  draft.balances[index] = { account, amount };
}

/** Capacity of a resource in the draft, or undefined when unknown. */
export function capacityOfDraft(draft: TransactionDraft, resource: ResourceId): number | undefined {
  return draft.resources.find((entry) => entry.resource === resource)?.capacity;
}
