/** Authoritative functional records and the observer's separate signal (VID-03). */
import type { Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import type { HealthEpisode } from "./health-schema.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";
import type { VillageNeedsError } from "./needs-types.ts";
import type { VisitsErrorCode } from "./visits-types.ts";

/** One appointment affecting this resident. Facts about unrelated households stay out. */
export interface CareAppointment {
  readonly fact: VillageFactId;
  readonly helper: ResidentId;
  readonly dependent: ResidentId;
  readonly from: Instant;
  readonly until: Instant;
  readonly reserved: number;
  readonly received: number;
  readonly refusal: VisitsErrorCode | "DECLINED" | "HELPER_UNAVAILABLE" | null;
}

/** Daily minutes. Missing care is measured against attendance, including incomplete visits. */
export interface CareMinutes {
  readonly required: number;
  readonly reserved: number;
  readonly received: number;
  readonly missing: number;
}

/** Observable habit totals from the needs clock, including the current partial interval. */
export interface HabitHistory {
  readonly restSeconds: number;
  readonly workSeconds: number;
  readonly portions: number;
  readonly drinks: number;
  readonly washes: number;
}

/** Ability to act at the current instant, separately from entry permission and stock. */
export interface FunctionalLimits {
  readonly canWork: boolean;
  readonly canSocialize: boolean;
  readonly canSelfCare: boolean;
  readonly assisted: boolean;
}

/** Private engine state. Observers receive only the independent HealthSignal projection. */
export interface VillageHealth {
  readonly formatVersion: 1;
  readonly profile: 1;
  readonly resident: ResidentId;
  readonly at: Instant;
  readonly active: readonly HealthEpisode[];
  readonly care: CareMinutes;
  readonly appointments: readonly CareAppointment[];
  readonly habits: HabitHistory;
  readonly limits: FunctionalLimits;
}

/** A perceived restriction, with no episode id, cause, duration or forecast. */
export interface HealthSignal {
  readonly resident: ResidentId;
  readonly at: Instant;
  readonly signal: "REDUCED_ACTIVITY";
}

export interface VillageHealthError {
  readonly code:
    | VillageNeedsError["code"]
    | "INVALID_HEALTH"
    | "DUPLICATE_FACT"
    | "HEALTH_RESTRICTION"
    | "CARE_COMMITMENT";
}

export type HealthResult<T> = Result<T, VillageHealthError>;
