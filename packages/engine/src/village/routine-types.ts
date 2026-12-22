/** The domestic time, earnings and reservation audit trail (ADR 0049). */
import type { Instant } from "./calendar.ts";
import type { DrawReceipt } from "./draws.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";
import type { LedgerConflictCode, LedgerErrorCode, VillageLedger } from "./ledger-types.ts";
import type { RoutineOffer, RoutinePending } from "./routine-schema.ts";
import type {
  AccountId,
  ResourceId,
  TransactionConflict,
  TransactionState,
} from "./transaction-types.ts";
import type { VillageVisits, VisitsErrorCode } from "./visits-types.ts";

/** Structural failures publish neither agenda nor monetary changes. */
export interface RoutineError {
  readonly code:
    | "INVALID_DAY"
    | "INVALID_CONTEXT"
    | "INVALID_PENDING"
    | "INVALID_ACCOUNT"
    | "INVALID_CURRENCY"
    | "DUPLICATE_EVENT"
    | "DUPLICATE_OPERATION"
    | "INVALID_QUEUE";
}

/** Previously parsed village records used by a personal decision. */
export interface RoutineContext {
  readonly foundation: VillageFoundation;
  readonly pending?: readonly RoutinePending[];
  readonly journal?: readonly RoutineDecision[];
  readonly visits: VillageVisits;
  readonly ledger: VillageLedger;
}

/** An infeasible known option, without disclosing a companion's other activities. */
export type RoutineRefusal =
  | VisitsErrorCode
  | LedgerConflictCode
  | LedgerErrorCode
  | "COMPANION_ABSENT"
  | "INVITATION_DECLINED";

/** One comparable decision including its time and cash opportunity cost. */
export interface RoutineOption {
  readonly activity: RoutineOffer["activity"] | "WAIT";
  readonly eventId: VillageFactId | null;
  readonly place: VillagePlaceId | null;
  readonly seconds: number;
  readonly score: number;
  readonly net: number;
  readonly paymentAt: Instant | null;
  readonly order: RoutinePending["order"] | null;
}

/** The best available alternative and local refusals at a known starting time. */
export interface RoutineDecision {
  readonly from: Instant;
  readonly chosen: RoutineOption;
  readonly foregone: RoutineOption | null;
  readonly refused: readonly { readonly eventId: VillageFactId; readonly reason: RoutineRefusal }[];
}

/** Disjoint durations in seconds, including obligations from the opening agenda. */
export interface RoutineTime {
  readonly prior: number;
  readonly transit: number;
  readonly work: number;
  readonly rest: number;
  readonly meal: number;
  readonly leisure: number;
  readonly free: number;
}

/** The account's actual opening and closing balances and the day's transfers. */
export interface RoutineMoney {
  readonly opening: number;
  /** Work earned in this day, including deferred wages. */
  readonly accrued: number;
  /** Cash received in this day, including the previous midnight's transfers. */
  readonly income: number;
  readonly expenses: number;
  readonly closing: number;
}

/** A closed personal day with all chosen changes, in stable decision order. */
export interface RoutineDayOutcome {
  readonly day: number;
  readonly resident: ResidentId;
  readonly account: AccountId;
  readonly currency: ResourceId;
  readonly visits: VillageVisits;
  readonly ledger: VillageLedger;
  readonly journal: readonly RoutineDecision[];
  readonly pending: readonly RoutinePending[];
  readonly time: RoutineTime;
  readonly money: RoutineMoney;
}

/** Why the resource remained unavailable to this holder. */
export interface RoutineSlotRefusal {
  readonly holder: AccountId;
  readonly reason: TransactionConflict["code"] | "UNUSED_RENEWAL" | "UNKNOWN" | "DECLINED";
}

/** The exclusive grant, its actual use and the tie-break receipts for this block. */
export interface RoutineGrant {
  readonly from: Instant;
  readonly until: Instant;
  readonly holder: AccountId | null;
  readonly used: boolean;
  readonly refused: readonly RoutineSlotRefusal[];
  readonly draws: readonly DrawReceipt[];
}

/** Ordered grants and the complete TEM-04 evidence behind those grants. */
export interface RoutineQueueOutcome {
  readonly slots: readonly RoutineGrant[];
  readonly state: TransactionState;
}
