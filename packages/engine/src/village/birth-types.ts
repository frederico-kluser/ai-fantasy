/** Public individual, household and care evidence for VID-05 (ADR 0060). */
import type { Result } from "../domain/result.ts";
import type { BirthLoss, VillageBirthPlan } from "./birth-schema.ts";
import type { Instant } from "./calendar.ts";
import type { DrawReceipt } from "./draws.ts";
import type { VillageFamily } from "./family-types.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { HousingErrorCode, VillageHousing } from "./housing-types.ts";
import type { HouseholdId, ResidentId, VillageFactId } from "./ids.ts";
import type { VillageLifeState } from "./life-types.ts";

/** Four authoritative books at one opening revision. */
export interface VillageBirthContext {
  readonly foundation: VillageFoundation;
  readonly life: VillageLifeState;
  readonly family: VillageFamily;
  readonly housing: VillageHousing;
  /** Terminal receipts already reflected in these books before a new plan opens. */
  readonly losses?: readonly BirthLoss[];
}

/** An active case remains attached to the same person across every move. */
export type BirthPhase =
  "INELIGIBLE" | "NOT_STARTED" | "EARLY" | "LATE" | "INTERRUPTED" | "NO_BIRTH" | "BORN";

/** The actual per-opportunity draw, never a directed control. */
export interface BirthDecision {
  readonly stage: "START" | "OUTCOME";
  readonly threshold: number;
  readonly receipt: DrawReceipt;
}

/** The household at the latest causal cut, frozen upon closure. */
export interface VillageBirthCase {
  readonly caseId: VillageFactId;
  readonly carrier: ResidentId;
  readonly at: Instant;
  readonly dueAt: Instant | null;
  readonly stageAt: Instant | null;
  readonly phase: BirthPhase;
  readonly finishedAt: Instant | null;
  readonly household: HouseholdId | null;
  readonly decisions: readonly BirthDecision[];
}

/** The sole population increment for a settled case. */
export interface VillageBirthEvent {
  readonly fact: VillageFactId;
  readonly at: Instant;
  readonly resident: ResidentId;
  readonly caseId: VillageFactId;
  readonly carrier: ResidentId;
  readonly household: HouseholdId | null;
  readonly ordinal: number | null;
  readonly housing: "SETTLED" | "FULL" | "NO_HOME";
}

/** Daily responsibility, independent of the minutes actually attended in VID-03. */
export interface BirthSupport {
  readonly dependent: ResidentId;
  readonly required: number;
  readonly caregivers: readonly ResidentId[];
  readonly unassigned: number;
}

/** Only births already settled to life.instant appear in the event book. */
export interface VillageBirthState extends VillageBirthContext {
  readonly formatVersion: 1;
  readonly profile: 1;
  readonly plan: VillageBirthPlan;
  readonly cases: readonly VillageBirthCase[];
  readonly births: readonly VillageBirthEvent[];
  readonly losses: readonly BirthLoss[];
  readonly support: readonly BirthSupport[];
}

/** Expected failure with no partially modified world. */
export interface VillageBirthError {
  readonly code:
    | HousingErrorCode
    | "INVALID_BIRTH_PLAN"
    | "INVALID_BIRTH_CONTEXT"
    | "INVALID_BIRTH_CHECKPOINT"
    | "INVALID_INSTANT"
    | "INVALID_BIRTH"
    | "INVALID_FAMILY"
    | "INVALID_DRAW"
    | "FACT_CONFLICT"
    | "OVERLAPPING_CASE"
    | "INACTIVE_RESIDENT";
}

export type BirthResult<T> = Result<T, VillageBirthError>;
