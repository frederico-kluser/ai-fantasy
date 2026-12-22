/** Public evidence and private replay values of the workshop (ADR 0058). */
import type { Instant } from "./calendar.ts";
import type { DrawReceipt } from "./draws.ts";
import type { EconomyLot, EconomyTool, LotPortion } from "./economy-types.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";
import type { LedgerReservationId, VillageLedger } from "./ledger-types.ts";
import type { Plan, WorkOrder, WorkshopPlan } from "./production-schema.ts";
import type { RoutinePending } from "./routine-schema.ts";
import type { RoutineDecision } from "./routine-types.ts";
import type { AccountId, OperationId, ResourceId } from "./transaction-types.ts";

/** An invalid journal is rejected without publishing any material or cash change. */
export interface ProductionError {
  readonly code:
    | "INVALID_PLAN"
    | "INVALID_INVENTORY"
    | "INVALID_SHIFT"
    | "INVALID_RESUME"
    | "INVALID_LOSS"
    | "LEDGER_FAILURE"
    | "DRAW_FAILURE"
    | "UNBALANCED";
  readonly work?: VillageFactId;
}

/** Local failure to secure a required resource. The accepted shift remains on the agenda. */
export interface ProductionRefusal {
  readonly work: VillageFactId;
  readonly at: Instant;
  readonly reason: "OUT_OF_SEASON" | "INSUFFICIENT_STOCK" | "NO_TOOL" | "NO_CAPACITY";
}

/** Output of a single closing. Each new root connects to the inputs through its work fact. */
export interface ProductionOutput {
  readonly lot: number;
  readonly resource: ResourceId;
  readonly amount: number;
}

interface Assignment {
  readonly from: Instant;
  readonly until: Instant;
  readonly worker: ResidentId;
  readonly place: VillagePlaceId;
  readonly account: AccountId;
}

/** One effective transformation. Consumed includes the recipe's waste, excluding extra spills. */
export interface ProductionRecord extends Assignment {
  readonly work: VillageFactId;
  readonly recipe: WorkOrder["recipe"];
  readonly input: number;
  readonly tool: number | null;
  readonly resumed: VillageFactId | null;
  readonly minutes: number;
  readonly carried: number;
  readonly progress: number;
  readonly capacity: number;
  readonly batches: number;
  readonly reserved: number;
  readonly released: number;
  readonly consumed: number;
  readonly discarded: number;
  readonly waste: number;
  readonly origins: readonly LotPortion[];
  readonly outputs: readonly ProductionOutput[];
  readonly operations: readonly OperationId[];
}

/** Shift selection and promises of wages remain separate from material postings. */
export interface ProductionSchedule {
  readonly resident: ResidentId;
  readonly journal: readonly RoutineDecision[];
}

/** Canonical closing after the last effective interval of this day. */
export interface VillageProduction {
  readonly formatVersion: Plan["formatVersion"];
  readonly day: number;
  readonly sourceRemaining: number;
  readonly lots: readonly EconomyLot[];
  readonly tools: readonly EconomyTool[];
  readonly ledger: VillageLedger;
  /** Planned labor, including intervals that were interrupted or lacked material. */
  readonly schedules: readonly ProductionSchedule[];
  /** Proposed terms keyed by work fact. Payroll must assess actual service before settlement. */
  readonly pending: readonly RoutinePending[];
  /** Only these intervals prove actual service. Carried minutes were worked previously. */
  readonly journal: readonly ProductionRecord[];
  readonly refused: readonly ProductionRefusal[];
  readonly draws: readonly DrawReceipt[];
}

export interface Shift extends Assignment {
  readonly order: WorkOrder;
}

export interface Allocation {
  readonly reserved: number;
  readonly capacity: number;
  readonly reservation: LedgerReservationId | null;
}

export interface Job extends Allocation {
  readonly shift: Shift;
  readonly operations: OperationId[];
  readonly carried: number;
}

export interface Workshop {
  readonly plan: WorkshopPlan;
  ledger: VillageLedger;
  nextOperation: number;
  sourceRemaining: number;
  readonly lots: Map<number, EconomyLot>;
  readonly tools: Map<number, EconomyTool>;
  readonly active: Map<VillageFactId, Job>;
  readonly progress: Map<VillageFactId, ProductionRecord>;
  readonly journal: ProductionRecord[];
  readonly refused: ProductionRefusal[];
  readonly draws: DrawReceipt[];
}
