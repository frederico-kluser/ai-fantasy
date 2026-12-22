/**
 * Public values of the village housing-rights contract (village.md §3.2, §3.4
 * and §8; ADR 0048, LAR-05). A house has an exclusive title holder, explicit
 * use and possession rights and residents bound by occupancy rights. Each right
 * names its holder, scope, validity, transfer authorization and allowed end
 * causes; rights end only through a valid cause recorded in a fact. Effective
 * dates of transitions are kept apart from the dates a resident learned of
 * them. The state stores integers, stable ids and closed vocabulary only.
 */
import type { Instant } from "./calendar.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";

/** Version of the canonical village housing state and its opening document. */
export const HOUSING_FORMAT_VERSION = 1;

/** Closed vocabulary of housing rights: title, use, possession and occupancy. */
export const HOUSING_RIGHT_KINDS = ["TITLE", "USE", "POSSESSION", "OCCUPANCY"] as const;

/** Kind of one housing right. */
export type HousingRightKind = (typeof HOUSING_RIGHT_KINDS)[number];

/** Closed vocabulary of what a right covers. */
export const HOUSING_RIGHT_SCOPES = ["WHOLE", "DWELLING", "WORK", "CUSTODY"] as const;

/** Scope of one housing right. */
export type HousingScope = (typeof HOUSING_RIGHT_SCOPES)[number];

/** Who may transfer a right: its holder or nobody. */
export const HOUSING_TRANSFER_AUTHORIZATIONS = ["HOLDER", "NONE"] as const;

/** Transfer authorization recorded on a right. */
export type HousingTransferAuthorization = (typeof HOUSING_TRANSFER_AUTHORIZATIONS)[number];

/** Closed vocabulary of valid end causes, in canonical order. */
export const HOUSING_END_CAUSES = [
  "TRANSFER",
  "CONTRACT_END",
  "VOLUNTARY_EXIT",
  "EVICTION",
  "TERM_END",
] as const;

/** Cause that ends a housing right. */
export type HousingEndCause = (typeof HOUSING_END_CAUSES)[number];

/** Closed vocabulary of housing rights transitions (fact kinds). */
export const HOUSING_TRANSITION_KINDS = [
  "GRANT",
  "TRANSFER",
  "MOVE",
  "EXIT",
  "EVICTION",
  "BIRTH",
] as const;

/** Kind of one housing transition. */
export type HousingTransitionKind = (typeof HOUSING_TRANSITION_KINDS)[number];

/** Expected failures of the housing operations, as values. */
export const HOUSING_ERROR_CODES = [
  "UNSUPPORTED_HOUSING_VERSION",
  "INVALID_HOUSING",
  "INVALID_HOUSING_OPENING",
  "INVALID_FOUNDATION",
  "INVALID_INPUT",
  "FACT_EXISTS",
  "INVALID_RIGHT",
  "UNKNOWN_RESIDENT",
  "UNKNOWN_PLACE",
  "UNKNOWN_RIGHT",
  "UNKNOWN_TRANSITION",
  "TITLE_REQUIRED",
  "TRANSFER_NOT_AUTHORIZED",
  "EVICTION_NOT_AUTHORIZED",
  "MOVE_NOT_AUTHORIZED",
  "NO_OCCUPANCY",
  "INVALID_DEPENDENT",
  "RIGHT_NOT_ENDABLE",
  "RESIDENT_ERASED",
  "TITLE_CONFLICT",
  "CAPACITY_EXCEEDED",
  "OCCUPANCY_CONFLICT",
] as const;

/** Code of an expected housing failure. */
export type HousingErrorCode = (typeof HOUSING_ERROR_CODES)[number];

/** Id of one housing right; ids only grow and are never recycled. */
export type HousingRightId = number & { readonly __brand: "VillageHousingRightId" };

/** Recorded end of a housing right: cause, instant and transition fact. */
export interface HousingRightEnd {
  readonly cause: HousingEndCause;
  readonly at: Instant;
  readonly fact: VillageFactId;
}

/**
 * One housing right. `from`/`until` fix validity; `end` records an earlier
 * ending with its cause and transition. `endCauses` is the contractual set of
 * causes that may end the right; `transfer` authorizes a holder transfer.
 */
export interface HousingRight {
  readonly id: HousingRightId;
  readonly kind: HousingRightKind;
  readonly holder: ResidentId;
  readonly place: VillagePlaceId;
  readonly scope: HousingScope;
  readonly from: Instant;
  readonly until: Instant | null;
  readonly transfer: HousingTransferAuthorization;
  readonly endCauses: readonly HousingEndCause[];
  readonly end: HousingRightEnd | null;
}

/** Declared integer cost of one home, in the campaign's account unit. */
export interface HousingCost {
  readonly place: VillagePlaceId;
  readonly amount: number;
}

/**
 * One housing fact: rights created and ended at an effective instant. `cause`
 * is the cause of the ended rights, or null for a pure grant.
 */
export interface HousingTransition {
  /** Principal who had to be authorized immediately before this fact. */
  readonly actor: ResidentId;
  readonly fact: VillageFactId;
  readonly kind: HousingTransitionKind;
  readonly place: VillagePlaceId;
  readonly effectiveAt: Instant;
  readonly created: readonly HousingRightId[];
  readonly ended: readonly HousingRightId[];
  readonly residents: readonly ResidentId[];
  readonly cause: HousingEndCause | null;
}

/** What a knowledge notice is about: a transition fact or a right. */
export type HousingNoticeSubject =
  | { readonly kind: "TRANSITION"; readonly fact: VillageFactId }
  | { readonly kind: "RIGHT"; readonly right: HousingRightId };

/** When one resident learned of a transition or a right. */
export interface HousingNotice {
  readonly fact: VillageFactId;
  readonly resident: ResidentId;
  readonly subject: HousingNoticeSubject;
  readonly learnedAt: Instant;
}

/** Closed and canonical housing state of one campaign. */
export interface VillageHousing {
  readonly formatVersion: typeof HOUSING_FORMAT_VERSION;
  readonly costs: readonly HousingCost[];
  readonly rights: readonly HousingRight[];
  readonly transitions: readonly HousingTransition[];
  readonly notices: readonly HousingNotice[];
  readonly nextRight: number;
}

/** Opening document of the housing registry: declared costs by home. */
export interface VillageHousingOpening {
  readonly formatVersion: typeof HOUSING_FORMAT_VERSION;
  readonly costs: readonly HousingCost[];
}

/** Expected housing failure; `chain` names the active rights involved. */
export interface HousingError {
  readonly code: HousingErrorCode;
  readonly field?: string;
  readonly fact?: VillageFactId;
  readonly right?: HousingRightId;
  readonly chain?: readonly HousingRightId[];
  readonly resident?: ResidentId;
  readonly holder?: ResidentId;
  readonly place?: VillagePlaceId;
  readonly capacity?: number;
  readonly count?: number;
}

/** Request for a use or possession right granted by the title holder. */
export interface HousingGrantRequest {
  readonly fact: VillageFactId;
  readonly place: VillagePlaceId;
  readonly grantor: ResidentId;
  readonly holder: ResidentId;
  readonly kind: "USE" | "POSSESSION";
  readonly scope: HousingScope;
  readonly effectiveAt: Instant;
  readonly until: Instant | null;
  readonly endCauses: readonly HousingEndCause[];
}

/** Request for a title transfer, with optional rights to end by contract. */
export interface HousingTitleTransferRequest {
  readonly fact: VillageFactId;
  readonly place: VillagePlaceId;
  readonly seller: ResidentId;
  readonly buyer: ResidentId;
  readonly effectiveAt: Instant;
  readonly endRights?: readonly HousingRightId[];
}

/** Request to move a resident and explicit dependents to another home. */
export interface HousingMoveRequest {
  readonly fact: VillageFactId;
  readonly resident: ResidentId;
  readonly dependents: readonly ResidentId[];
  readonly to: VillagePlaceId;
  readonly effectiveAt: Instant;
}

/** Request for a voluntary exit from the resident's current home. */
export interface HousingExitRequest {
  readonly fact: VillageFactId;
  readonly resident: ResidentId;
  readonly effectiveAt: Instant;
}

/** Request for an eviction by the title holder. */
export interface HousingEvictionRequest {
  readonly fact: VillageFactId;
  readonly requester: ResidentId;
  readonly resident: ResidentId;
  readonly place: VillagePlaceId;
  readonly effectiveAt: Instant;
}

/** Request to record when a resident learned of a transition or a right. */
export interface HousingNoticeRequest {
  readonly fact: VillageFactId;
  readonly resident: ResidentId;
  readonly subject: HousingNoticeSubject;
  readonly learnedAt: Instant;
}

/** Accepted change: the new state and the transition fact it appended. */
export interface HousingChange {
  readonly housing: VillageHousing;
  readonly transition: HousingTransition;
}

/** Accepted notice: the new state and the notice it appended. */
export interface HousingNoticeChange {
  readonly housing: VillageHousing;
  readonly notice: HousingNotice;
}

/** Owner, occupants, active rights, cost and capacity of one house. */
export interface HouseSummary {
  readonly place: VillagePlaceId;
  readonly capacity: number;
  readonly cost: number;
  readonly owner: ResidentId | null;
  readonly occupants: readonly ResidentId[];
  readonly rights: readonly HousingRight[];
}

/** One observable home option with free capacity at an instant. */
export interface HousingAlternative {
  readonly place: VillagePlaceId;
  readonly capacity: number;
  readonly free: number;
  readonly cost: number;
  readonly owner: ResidentId | null;
}

/** Observable housing situation of one resident at an instant. */
export interface HousingSituation {
  readonly resident: ResidentId;
  readonly housed: boolean;
  readonly houses: readonly VillagePlaceId[];
  readonly rights: readonly HousingRight[];
  readonly alternatives: readonly HousingAlternative[];
}
