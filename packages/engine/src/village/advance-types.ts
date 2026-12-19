/**
 * Public values of the village advance contract (village.md §3.4 and §8,
 * ADR 0038, TEM-05). The advance closes intervals on demand: it integrates
 * passive counters, processes due agenda events through a pure rule and the
 * transaction reducer, and returns the closed state, the causal history and
 * the next wake. Every value is integer data; no clock, I/O, randomness or
 * model enters the advance.
 */
import type { Instant } from "./calendar.ts";
import type { DrawReceipt } from "./draws.ts";
import type {
  ScheduleAction,
  ScheduleAgenda,
  ScheduleEntry,
  ScheduleError,
  ScheduleLimits,
} from "./schedule.ts";
import type {
  TransactionContract,
  TransactionEffect,
  TransactionError,
  TransactionIntention,
  TransactionReceipt,
  TransactionShock,
  TransactionState,
} from "./transaction-types.ts";

/** Id of one passive counter: a safe integer ≥ 0. */
export type PassiveCounterId = number & { readonly __brand: "VillagePassiveCounterId" };

/** Direction in which a threshold is crossed. */
export type PassiveThresholdDirection = "RISE" | "FALL";

/**
 * A counter threshold: RISE fires when the level reaches the threshold from
 * below (level >= threshold); FALL fires when it reaches the threshold from
 * above (level <= threshold). The level side before and after a step is the
 * only latch: returning to the other side re-arms the crossing.
 */
export interface PassiveThreshold {
  readonly level: number;
  readonly direction: PassiveThresholdDirection;
}

/**
 * One passive counter of a village state. `level` is the whole part and
 * `remainder` the remainder of `z = scale × level + remainder`; a rate of
 * `rate` units per `scale` seconds advances `z` exactly over an interval.
 */
export interface PassiveCounter {
  readonly id: PassiveCounterId;
  readonly level: number;
  readonly remainder: number;
  readonly rate: number;
  readonly scale: number;
  readonly min: number;
  readonly max: number;
  readonly thresholds: readonly PassiveThreshold[];
}

/** One threshold crossing observed at the closed instant. */
export interface ThresholdCrossing {
  readonly counterId: PassiveCounterId;
  readonly level: number;
  readonly direction: PassiveThresholdDirection;
}

/** Expected failures of the advance, as values. */
export type VillageAdvanceErrorCode =
  | "INVALID_INSTANT"
  | "PAST_INSTANT"
  | "INVALID_STATE"
  | "INVALID_COUNTER"
  | "COUNTER_OVERFLOW"
  | "SCHEDULE_ERROR"
  | "TRANSACTION_ERROR";

/** An expected advance failure, with the smallest reproducible diagnosis. */
export interface VillageAdvanceError {
  readonly code: VillageAdvanceErrorCode;
  readonly instant?: Instant;
  readonly target?: Instant;
  readonly closedAt?: Instant;
  readonly field?: string;
  readonly counterId?: PassiveCounterId;
  readonly eventId?: number;
  readonly schedule?: ScheduleError;
  readonly transaction?: TransactionError;
}

/**
 * Closed advance state: the last closed instant, the transaction state closed
 * at it, the pending agenda (all entries after the instant), the passive
 * counters ordered by id and whether the operator paused the world.
 */
export interface VillageAdvanceState {
  readonly instant: Instant;
  readonly transaction: TransactionState;
  readonly agenda: ScheduleAgenda;
  readonly counters: readonly PassiveCounter[];
  readonly paused: boolean;
}

/** Values that open an advance state; the agenda must be closed at `instant`. */
export interface VillageAdvanceFoundation {
  readonly instant: Instant;
  readonly transaction: TransactionState;
  readonly agenda: ScheduleAgenda;
  readonly counters?: readonly PassiveCounter[];
  readonly paused?: boolean;
}

/** Read-only view a rule receives for the event it is answering. */
export interface VillageRuleView {
  readonly instant: Instant;
  /** Transaction state before this instant's transaction reducer runs. */
  readonly transaction: TransactionState;
  /** Counters already integrated to `instant`, before rule replacements. */
  readonly counters: readonly PassiveCounter[];
}

/** What one event decides: schedule actions, typed transaction entries and counter updates. */
export interface VillageDecision {
  readonly actions?: readonly ScheduleAction[];
  readonly shocks?: readonly TransactionShock[];
  readonly contracts?: readonly TransactionContract[];
  readonly intentions?: readonly TransactionIntention[];
  readonly counters?: readonly PassiveCounter[];
}

/** A pure rule: it receives one consumed agenda entry and returns its decision. */
export type VillageRule = (entry: ScheduleEntry, view: VillageRuleView) => VillageDecision;

/** One causal record of the advance, in closed-instant and processing order. */
export interface VillageAdvanceRecord {
  readonly instant: Instant;
  readonly processed: readonly ScheduleEntry[];
  readonly issued: readonly TransactionReceipt[];
  readonly replayed: readonly TransactionReceipt[];
  readonly effects: readonly TransactionEffect[];
  readonly draws: readonly DrawReceipt[];
  readonly crossings: readonly ThresholdCrossing[];
}

/** The next wake of a closed state: the earliest pending event and/or threshold crossing. */
export interface VillageAdvanceWake {
  readonly instant: Instant;
  /** Earliest pending entry at `instant`, or null when only a threshold wakes it. */
  readonly entry: ScheduleEntry | null;
  /** Counters whose next threshold crosses at `instant`, ordered by counter id. */
  readonly counterIds: readonly PassiveCounterId[];
}

/** Why the advance stopped. */
export type VillageAdvanceOutcome =
  | { readonly kind: "REACHED"; readonly instant: Instant }
  | { readonly kind: "IDLE"; readonly instant: Instant }
  | {
      readonly kind: "THRESHOLD";
      readonly instant: Instant;
      readonly crossings: readonly ThresholdCrossing[];
    }
  | { readonly kind: "PAUSED"; readonly instant: Instant };

/** The closed state and evidence of what the advance did. */
export interface VillageAdvanceResult {
  readonly state: VillageAdvanceState;
  readonly outcome: VillageAdvanceOutcome;
  readonly history: readonly VillageAdvanceRecord[];
  readonly nextWake: VillageAdvanceWake | null;
}

/** Optional advance parameters; the agenda limits default to TEM-03's contract. */
export interface VillageAdvanceOptions {
  readonly scheduleLimits?: ScheduleLimits;
}
