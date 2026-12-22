/** Functional deficits, calendar and evidence for one household member (VID-02). */
import type { Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import type { VillageFactId } from "./ids.ts";
import type { LossOrder, TransferOrder } from "./ledger-types.ts";
import type { VillageLifeState } from "./life-types.ts";
import type { NeedsActivity, NeedsCharge, NeedsOpening } from "./needs-schema.ts";
import type { RoutineContext, RoutineError, RoutineRefusal } from "./routine-types.ts";
import type { AgendaStay } from "./visits-types.ts";

/** Existing engine records at one closed instant, prior to this profile's work. */
export interface VillageNeedsContext extends Pick<
  RoutineContext,
  "foundation" | "ledger" | "visits"
> {
  readonly life: VillageLifeState;
}

/** Stable order of the TEM-05 counters, also used to record simultaneous crossings. */
export const NEED_IDS = ["fatigue", "hunger", "thirst", "hygiene"] as const;
export type VillageNeed = (typeof NEED_IDS)[number];
export type NeedValues = Readonly<Record<VillageNeed, number>>;

/** Additional functional interruption of an interval admitted under VID-03. */
export interface NeedsRestriction {
  readonly at: Instant;
  readonly reason: "HEALTH" | "CARE";
}

/** One dated cause or a tie of causes. A charge alone leaves an activity running. */
export interface NeedsWake {
  readonly at: Instant;
  readonly urgent: readonly VillageNeed[];
  readonly alarm: boolean;
  readonly completed: boolean;
  readonly charge: boolean;
  readonly restriction?: NeedsRestriction["reason"];
}

/** A stock exit and its requested relief, capped at zero by the exact counter. */
export interface NeedsConsumption extends LossOrder {
  readonly need: VillageNeed;
  readonly relief: number;
}

interface ActivityStart {
  readonly from: Instant;
  readonly activity: NeedsActivity["activity"];
  readonly eventId: VillageFactId | null;
  readonly consumption: NeedsConsumption | null;
}

/** The provisional stay is committed only up to the actual stopping time. */
export interface ActiveNeedsInterval extends ActivityStart {
  readonly until: Instant;
  readonly alarm: Instant | null;
  readonly stay: AgendaStay | null;
  readonly wage: TransferOrder | null;
  readonly restriction?: NeedsRestriction;
}

/** Closed activity, disclosing only events that actually happened. */
export interface NeedsHistoryEntry extends ActivityStart {
  readonly until: Instant;
  readonly urgent: readonly VillageNeed[];
  readonly alarm: boolean;
  readonly completed: boolean;
  readonly restriction?: NeedsRestriction["reason"];
}

/** Authorized continuation. The life instant is the only clock for the resident. */
export interface VillageNeedsState
  extends VillageNeedsContext, Omit<NeedsOpening, "levels" | "charges"> {
  readonly profile: 1;
  readonly levels: NeedValues;
  readonly remainders: NeedValues;
  readonly charges: readonly NeedsCharge[];
  readonly active: ActiveNeedsInterval | null;
  readonly history: readonly NeedsHistoryEntry[];
}

/** Local refusals never publish a partial stock, clock or agenda change. */
export interface VillageNeedsError {
  readonly code:
    | RoutineError["code"]
    | RoutineRefusal
    | "INVALID_OPENING"
    | "INVALID_STOCK"
    | "INVALID_CHARGE"
    | "INVALID_ACTIVITY"
    | "CARE_REQUIRED"
    | "UNFIT_FOR_WORK"
    | "BUSY"
    | "NO_ACCESS"
    | "WAIT_PREFERRED"
    | "INVALID_LIFE"
    | "INVALID_COUNTER";
}

export type NeedsResult<T> = Result<T, VillageNeedsError>;
