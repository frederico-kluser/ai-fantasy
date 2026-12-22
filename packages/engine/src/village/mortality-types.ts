/** Identity, exposure history and unresolved claims survive the end of one life. */
import type { VillageArchive } from "./archive-types.ts";
import type { Instant } from "./calendar.ts";
import type { DrawReceipt } from "./draws.ts";
import type { VillageFamily } from "./family-types.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { HousingRight, VillageHousing } from "./housing-types.ts";
import type { VillageFactId, ResidentId } from "./ids.ts";
import type { LedgerObligation, LedgerBalanceRow, VillageLedger } from "./ledger-types.ts";
import type { VillageLifeState } from "./life-types.ts";
import type { RoutinePending } from "./routine-schema.ts";
import type { AccountId } from "./transaction-types.ts";

/** Previously validated books at the start of the exposure window. */
export interface MortalityContext {
  readonly foundation: VillageFoundation;
  readonly life: VillageLifeState;
  readonly family: VillageFamily;
  readonly ledger: VillageLedger;
  readonly housing: VillageHousing;
  readonly archive: VillageArchive;
}

/** Rates per ten million exposure-years. Order is age, illness, injury and incapacity. */
export type Rates = readonly [number, number, number, number];

/** No segment extends beyond the first terminal event. */
export interface RiskSegment {
  readonly from: Instant;
  readonly until: Instant;
  readonly step: number;
  readonly rates: Rates;
}

/** The draw belongs to the resident and opening, never the number of intervening reads. */
export interface MortalityRisk {
  readonly draw: DrawReceipt;
  readonly threshold: number;
  readonly remaining: number;
  readonly seconds: number;
  readonly segments: readonly RiskSegment[];
}

/** An external shock has a source fact. Background exits have a weighted cause receipt. */
export interface DeathEvent {
  readonly resident: ResidentId;
  readonly fact: VillageFactId;
  readonly at: Instant;
  readonly cause: "AGE" | "ILLNESS" | "INJURY" | "INCAPACITY" | "ACCIDENT" | "DISASTER";
  readonly source: VillageFactId | null;
  readonly contenders: readonly VillageFactId[];
  readonly draw: DrawReceipt | null;
}

/** This is a handoff to succession, not a payment or reassignment of title. */
export interface VillageEstate {
  readonly resident: ResidentId;
  readonly death: VillageFactId;
  readonly accounts: readonly AccountId[];
  readonly balances: readonly LedgerBalanceRow[];
  readonly rights: readonly HousingRight[];
  readonly obligations: readonly LedgerObligation[];
  readonly payments: readonly RoutinePending[];
  readonly dependents: readonly ResidentId[];
}

/** One activity at the observation cut. Incomplete work cannot earn an entire new shift. */
export interface ActivityStatus {
  readonly eventId: VillageFactId;
  readonly status: "COMPLETED" | "INTERRUPTED" | "CANCELLED" | "PLANNED" | "ACTIVE";
  readonly seconds: number;
}

/** Engine-only view. Recipients must read their own authorized archive projection. */
export interface VillageMortality {
  readonly formatVersion: 1;
  readonly resident: ResidentId;
  readonly from: Instant;
  readonly at: Instant;
  readonly risk: MortalityRisk;
  readonly terminal: DeathEvent | null;
  readonly agenda: readonly ActivityStatus[];
  readonly estate: VillageEstate | null;
  readonly archive: VillageArchive;
}

/** A malformed proposal never publishes partial exposure or news. */
export interface MortalityError {
  readonly code:
    | "INVALID_MORTALITY"
    | "INVALID_OPENING"
    | "ALREADY_DEAD"
    | "FACT_CONFLICT"
    | "INVALID_NOTICE"
    | "INVALID_PAYMENT"
    | "DRAW_FAILURE"
    | "ARCHIVE_FAILURE";
}
