/** Classified exercises and the private formation record of PSI-04, profile 1. */
import { z } from "zod";
import type { Result } from "../domain/result.ts";
import { TRAIT_IDS, type TraitId } from "../presets/traits.ts";
import type { Instant } from "./calendar.ts";
import type { VillageEpisodeIndex } from "./episodes.ts";
import type { ResidentId } from "./ids.ts";
import type { VillageLifeState } from "./life-types.ts";
import { instantSchema } from "./schema.ts";

const exercise = z.strictObject({
  at: instantSchema.refine((at) => at >= 0),
  alias: z.int().positive(),
  channel: z.enum(["LESSON", "HABIT", "MODEL", "EXPERIENCE"]),
  trait: z.enum(TRAIT_IDS),
  signal: z.literal([-10000, -5000, 5000, 10000]),
});

export const formationDocument = z.strictObject({
  formatVersion: z.literal(1),
  resident: z
    .int()
    .nonnegative()
    .transform((n) => (n + 0) as ResidentId),
  experiences: z.array(exercise),
});

/** The coordinator supplies a synchronized life history, family document and private index. */
export interface VillageFormationContext {
  readonly life: VillageLifeState;
  readonly family: unknown;
  readonly episodes: VillageEpisodeIndex;
}

/** Public input. Receipt numbers are local to the resident and the time of receipt. */
export type VillageFormationRequest = z.input<typeof formationDocument>;
export type Exercise = Readonly<z.output<typeof exercise>>;

export interface Practice extends Exercise {
  readonly exercise: number;
  readonly age: number;
  readonly person: ResidentId | null;
  readonly caregiver: boolean;
  readonly importance: number;
  readonly fidelity: number;
  readonly rate: number;
}

/** Inclusive indexes in one track's samples. Days count distinct qualifying civil days. */
export interface FormationWindow {
  readonly first: number;
  readonly last: number;
  readonly count: number;
  readonly days: number;
  readonly from: Instant;
  readonly through: Instant;
}

/** One effective step at a day boundary, before the daily tendency decay. */
export interface TraitChange {
  readonly at: Instant;
  readonly before: number;
  readonly after: number;
  readonly tendency: number;
  readonly window: FormationWindow;
}

/** A private audit trail of the classified receipts, qualified window and actual steps. */
export interface VillageTraitTrack {
  readonly samples: readonly (Practice & { readonly tendency: number })[];
  readonly changes: readonly TraitChange[];
  readonly pending: FormationWindow | null;
  readonly fixed: number;
  readonly tendency: number;
  readonly effective: number;
}

/** Derived exclusively from one resident's experiences. A replay starts from the journal. */
export interface VillageFormation {
  readonly formatVersion: 1;
  readonly profile: 1;
  readonly resident: ResidentId;
  readonly since: Instant;
  readonly at: Instant;
  readonly sensitivities: { readonly novelty: number; readonly rhythm: number };
  readonly tracks: Readonly<Record<TraitId, VillageTraitTrack>>;
}

/** Refusals reveal no inaccessible source or other resident's private profile. */
export interface VillageFormationError {
  readonly code:
    | "INVALID_FORMATION"
    | "INVALID_CONTEXT"
    | "UNKNOWN_RESIDENT"
    | "UNVERIFIED_AGE"
    | "INVALID_EXPERIENCE"
    | "DUPLICATE_EXERCISE"
    | "INVALID_DISPOSITION";
}
export type FormationResult<T> = Result<T, VillageFormationError>;
