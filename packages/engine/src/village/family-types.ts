/**
 * Family ties of the village (VID-04, ADR 0050). Ancestry is an opening
 * record. Later facts describe the separate roles of raising a child, legal
 * parenthood, care and living together. No record contains a social verdict.
 */
import type { Bp } from "../domain/bp.ts";
import type { Instant } from "./calendar.ts";
import type { DrawError, DrawKey, DrawReceipt } from "./draws.ts";
import type { KinshipBond } from "./foundation-types.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";

/** Closed document version of VID-04. */
export const FAMILY_FORMAT_VERSION = 1;

/** Version of the synthetic age and variation rules, independent of the file format. */
export const FAMILY_PROFILE_VERSION = 1;

/** Social roles, each with its own start and end facts. */
export const FAMILY_LINK_KINDS = ["ADOPTION", "LEGAL_PARENT", "CARE", "COHABITATION"] as const;

/** A directed role, except for the symmetric COHABITATION relation. */
export type FamilyLinkKind = (typeof FAMILY_LINK_KINDS)[number];

/** A role from the parent, carer or housemate to the other resident. */
export interface FamilyLink {
  readonly kind: FamilyLinkKind;
  readonly source: ResidentId;
  readonly target: ResidentId;
  readonly fact: VillageFactId;
  readonly at: Instant;
}

/** Ends exactly one role. The link id is the opening fact of that role. */
export interface FamilyLinkEnd {
  readonly kind: "END";
  readonly link: VillageFactId;
  readonly fact: VillageFactId;
  readonly at: Instant;
}

/** One validated change to the family graph. */
export type FamilyEvent = FamilyLink | FamilyLinkEnd;

/** A synthetic starting sensitivity, with its two auditable inputs. */
export interface FamilySensitivity {
  readonly origin: Bp;
  readonly receipt: DrawReceipt;
  readonly value: Bp;
}

/** Individual variation. Neither axis represents ability, ethics or a belief. */
export interface FamilyVariation {
  readonly resident: ResidentId;
  readonly novelty: FamilySensitivity;
  readonly rhythm: FamilySensitivity;
}

/** The initial PARENT bonds of LAR-01 and a stable TEM-02 draw key. */
export interface FamilySeed {
  readonly key: DrawKey;
  readonly ancestry: readonly KinshipBond[];
}

/** One immutable family history over the VID-01 cohort identified by `cohort`. */
export interface VillageFamily extends FamilySeed {
  readonly formatVersion: typeof FAMILY_FORMAT_VERSION;
  readonly profile: typeof FAMILY_PROFILE_VERSION;
  readonly cohort: string;
  /** Members born after the opening. Absent in unchanged VID-04 cohorts. */
  readonly arrivals?:
    undefined | readonly { readonly resident: ResidentId; readonly at: Instant }[];
  readonly since: Instant;
  readonly instant: Instant;
  readonly variation: readonly FamilyVariation[];
  readonly events: readonly FamilyEvent[];
}

/** Active ties at a closed instant. An inspection does not grant a resident knowledge. */
export interface FamilyView {
  readonly parents: readonly ResidentId[];
  readonly children: readonly ResidentId[];
  readonly adopters: readonly ResidentId[];
  readonly adoptedChildren: readonly ResidentId[];
  readonly legalParents: readonly ResidentId[];
  readonly legalChildren: readonly ResidentId[];
  readonly caregivers: readonly ResidentId[];
  readonly dependents: readonly ResidentId[];
  readonly housemates: readonly ResidentId[];
}

/** Why a family operation was refused. */
export type FamilyErrorCode =
  | "INVALID_FAMILY"
  | "UNSUPPORTED_FAMILY_VERSION"
  | "INVALID_LIFE"
  | "COHORT_MISMATCH"
  | "VARIATION_MISMATCH"
  | "UNKNOWN_RESIDENT"
  | "DUPLICATE_BOND"
  | "TOO_MANY_PARENTS"
  | "FAMILY_CYCLE"
  | "IMPOSSIBLE_AGE"
  | "UNVERIFIED_AGE"
  | "INVALID_DRAW"
  | "FACT_CONFLICT"
  | "INACTIVE_LINK"
  | "SELF_LINK"
  | "PAST_EVENT"
  | "FUTURE_EVENT";

/** Typed refusal retaining the offending ancestry bond, event or draw cause. */
export interface FamilyError {
  readonly code: FamilyErrorCode;
  readonly bond?: KinshipBond;
  readonly fact?: VillageFactId;
  readonly resident?: ResidentId;
  readonly draw?: DrawError;
}
