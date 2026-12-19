/**
 * Public values of the village life-course contract (village.md §3.2 and
 * §3.4, ADR 0044, VID-01). A resident carries a birth record with its origin
 * uncertainty, the stored life position that decisions read (stage, care
 * dependency and functional capabilities) and the transitions already applied.
 * The state keeps the versioned civil calendar and integer ids only: no name,
 * age band, clinical parameter or organ simulation enters it.
 */
import type { Bp } from "../domain/bp.ts";
import type { CalendarSet, CivilDate, Instant, TimeError } from "./calendar.ts";
import type { ResidentId } from "./ids.ts";

/** Version of the canonical village life state document. */
export const LIFE_FORMAT_VERSION = 1;

/** Version of the age-step scenario that derives the initial position. */
export const LIFE_PROFILE_VERSION = 1;

/** Closed vocabulary of life stages, ordered from the first year of life. */
export const LIFE_STAGES = ["INFANT", "CHILD", "ADOLESCENT", "ADULT", "ELDER"] as const;

/** A life stage derived from the age steps and stored in the state. */
export type LifeStage = (typeof LIFE_STAGES)[number];

/** Closed vocabulary of care dependency. */
export const CARE_DEPENDENCIES = ["NONE", "PARTIAL", "FULL"] as const;

/** How much daily care the resident currently needs. */
export type CareDependency = (typeof CARE_DEPENDENCIES)[number];

/** Closed vocabulary of functional capabilities, in basis points (0..10000). */
export const FUNCTIONAL_CAPABILITIES = ["SELF_CARE", "MOBILITY", "WORK", "COGNITION"] as const;

/** Name of one functional capability. */
export type FunctionalCapability = (typeof FUNCTIONAL_CAPABILITIES)[number];

/** Functional capabilities stored for one resident, on the unipolar bp scale. */
export interface FunctionalCapabilities {
  readonly selfCare: Bp;
  readonly mobility: Bp;
  readonly work: Bp;
  readonly cognition: Bp;
}

/** One age step of the scenario: completed years, stage and capabilities. */
export interface LifeStep {
  /** Completed civil years at which this step starts, inclusive. */
  readonly fromAge: number;
  readonly stage: LifeStage;
  readonly capabilities: FunctionalCapabilities;
}

/** The value used in decisions: the stored stage, care and capabilities. */
export interface LifePosition {
  /** Index in the scenario steps; also the stable transition key within the resident. */
  readonly step: number;
  readonly stage: LifeStage;
  readonly care: CareDependency;
  readonly capabilities: FunctionalCapabilities;
}

/** Certainty of a birth record. */
export const BIRTH_CERTAINTIES = ["EXACT", "APPROXIMATE", "UNKNOWN"] as const;

/** How well the birth instant is known. */
export type BirthCertainty = (typeof BIRTH_CERTAINTIES)[number];

/** Declared methods for imputing one representative instant from an interval. */
export const BIRTH_IMPUTATION_METHODS = ["MIDPOINT"] as const;

/** Method used to identify an approximate birth date. */
export type BirthImputationMethod = (typeof BIRTH_IMPUTATION_METHODS)[number];

/** Closed vocabulary of the certainty of a dated life event. */
export const LIFE_DATE_CERTAINTIES = ["EXACT", "APPROXIMATE"] as const;

/** Certainty of a dated life event: an exact or an imputed date. */
export type LifeDateCertainty = (typeof LIFE_DATE_CERTAINTIES)[number];

/** An inclusive birth-instant interval supplied by the foundation. */
export interface BirthInterval {
  readonly earliest: Instant;
  readonly latest: Instant;
}

/** The one imputation recorded with the interval; it is never recomputed later. */
export interface BirthImputation {
  readonly method: BirthImputationMethod;
  readonly at: Instant;
}

/**
 * Birth data supplied by the foundation. Approximate data carries only the
 * explicit interval; creation records the imputation once. A legacy
 * presentation band is not an input: it neither dates an individual nor enters
 * the causal state.
 */
export type LifeBirthInput =
  | { readonly certainty: "EXACT"; readonly instant: Instant }
  | { readonly certainty: "APPROXIMATE"; readonly interval: BirthInterval }
  | { readonly certainty: "UNKNOWN" };

/** Birth record kept in the state, with the recorded imputation when approximate. */
export type LifeBirth =
  | { readonly certainty: "EXACT"; readonly instant: Instant }
  | {
      readonly certainty: "APPROXIMATE";
      readonly interval: BirthInterval;
      readonly imputation: BirthImputation;
    }
  | { readonly certainty: "UNKNOWN" };

/** One applied life transition; the step key is unique within the resident. */
export interface LifeTransition extends LifePosition {
  readonly effectiveAt: Instant;
  readonly certainty: LifeDateCertainty;
}

/** Life record of one resident, in resident-id order in the state. */
export interface ResidentLife {
  readonly resident: ResidentId;
  readonly birth: LifeBirth;
  readonly position: LifePosition;
  /** Applied transitions, in strictly increasing step order. */
  readonly transitions: readonly LifeTransition[];
}

/**
 * Canonical life state: epoch and civil calendar, the closed interval since
 * creation that anchors the initial position, the last applied instant and one
 * resident record per identity. Every decision reads `position`.
 */
export interface VillageLifeState {
  readonly formatVersion: typeof LIFE_FORMAT_VERSION;
  readonly profile: typeof LIFE_PROFILE_VERSION;
  readonly calendar: CalendarSet;
  readonly since: Instant;
  readonly instant: Instant;
  readonly residents: readonly ResidentLife[];
}

/** Expected failures of the life operations, as values (development-rules §4). */
export const LIFE_ERROR_CODES = [
  "UNSUPPORTED_LIFE_VERSION",
  "INVALID_LIFE_STATE",
  "INVALID_LIFE_SEED",
  "INVALID_CALENDAR",
  "INVALID_INSTANT",
  "PAST_INSTANT",
  "INVALID_RANGE",
  "UNKNOWN_RESIDENT",
  "MISSING_RESIDENT",
  "INVALID_BIRTH",
  "MISSING_POSITION",
  "UNEXPECTED_POSITION",
  "INVALID_POSITION",
  "TIME_ERROR",
] as const;

/** Error code of an expected life failure. */
export type LifeErrorCode = (typeof LIFE_ERROR_CODES)[number];

/** A typed life failure; expected failures are returned, never thrown. */
export interface LifeError {
  readonly code: LifeErrorCode;
  readonly resident?: ResidentId;
  readonly step?: number;
  readonly field?: string;
  readonly instant?: Instant;
  readonly target?: Instant;
  readonly timeError?: TimeError;
}

/** One resident's birth data and, when undated, its explicitly declared position. */
export interface LifeSeedResident {
  readonly resident: ResidentId;
  readonly birth: LifeBirthInput;
  /** Required when the birth is unknown; refused when the birth is dated. */
  readonly position?: LifePosition;
}

/** Seed of a new life state, one record per identity. */
export interface VillageLifeSeed {
  readonly residents: readonly LifeSeedResident[];
}

/** Chronological age read from the state, with the certainty of its date. */
export interface LifeAge {
  readonly years: number;
  readonly certainty: LifeDateCertainty;
}

/** Closed vocabulary of life-calendar events. */
export const LIFE_EVENT_KINDS = ["BIRTHDAY", "TRANSITION"] as const;

/** Kind of a life-calendar event. */
export type LifeEventKind = (typeof LIFE_EVENT_KINDS)[number];

/** One birthday observation from the TEM-01 civil calendar. */
export interface BirthdayLifeEvent {
  readonly kind: "BIRTHDAY";
  readonly resident: ResidentId;
  readonly year: number;
  readonly date: CivilDate;
  readonly instant: Instant;
  readonly suppressed: boolean;
  readonly certainty: LifeDateCertainty;
}

/** One future transition of a dated resident at the observed birthday. */
export interface TransitionLifeEvent {
  readonly kind: "TRANSITION";
  readonly resident: ResidentId;
  readonly step: number;
  readonly instant: Instant;
  readonly stage: LifeStage;
  readonly care: CareDependency;
  readonly capabilities: FunctionalCapabilities;
  readonly certainty: LifeDateCertainty;
}

/** A life-calendar event: a birthday or a future functional transition. */
export type LifeCalendarEvent = BirthdayLifeEvent | TransitionLifeEvent;
