/**
 * Public values of the village foundation contract (village.md §3.2, §3.4,
 * §5 and §7.1; ADR 0040, LAR-01). The document fixes the initial residents,
 * households, functional places and explicitly declared bonds. Presence,
 * residence, ownership and permission to enter are four separate relations:
 * a person keeps the same identity when an address changes. The foundation
 * holds integers and closed vocabulary names only, never presentation text.
 */
import type { CalendarSet, Instant } from "./calendar.ts";
import type { HouseholdId, ResidentId, VillageIdentityRegistry, VillagePlaceId } from "./ids.ts";

/** Version of the canonical village foundation document. */
export const FOUNDATION_FORMAT_VERSION = 1;

/** Kinds of functional places the foundation declares. */
export const PLACE_KINDS = ["HOME", "WORKSHOP", "SQUARE"] as const;

/** Kind of one functional place. */
export type PlaceKind = (typeof PLACE_KINDS)[number];

/** Privacy classification of a place; it describes observation, not entry. */
export const PLACE_PRIVACIES = ["PRIVATE", "PUBLIC", "RESTRICTED"] as const;

/** Privacy classification of one functional place. */
export type PlacePrivacy = (typeof PLACE_PRIVACIES)[number];

/** Closed vocabulary of what a place can offer. */
export const PLACE_OFFER_KINDS = ["SHELTER", "MEAL", "WORK", "LEISURE", "MEET"] as const;

/** Kind of one offer declared by a place. */
export type PlaceOfferKind = (typeof PLACE_OFFER_KINDS)[number];

/** Expected failures of the foundation operations, as values. */
export const FOUNDATION_ERROR_CODES = [
  "UNSUPPORTED_FOUNDATION_VERSION",
  "INVALID_FOUNDATION",
  "UNKNOWN_RESIDENT",
  "UNKNOWN_HOUSEHOLD",
  "UNKNOWN_PLACE",
  "INVALID_HOUSEHOLD",
  "INVALID_PLACE",
  "INVALID_OCCUPANCY",
  "PRESENCE_CONFLICT",
  "CAPACITY_EXCEEDED",
  "FAMILY_CYCLE",
  "DUPLICATE_OWNER",
  "DUPLICATE_BOND",
  "RESIDENCE_CONFLICT",
  "NO_RESIDENCE",
] as const;

/** Error code of an expected foundation failure. */
export type FoundationErrorCode = (typeof FOUNDATION_ERROR_CODES)[number];

/** What one offer of a place is and which residents know it. */
export interface PlaceOffer {
  readonly kind: PlaceOfferKind;
  /** Residents who know the offer, sorted with no repetition. */
  readonly knownBy: readonly ResidentId[];
}

/**
 * One occupancy interval `[from, until)` of a resident at a place. A foundation
 * declares only occupancy active at instant zero; the end remains explicit.
 */
export interface PlaceOccupancy {
  readonly resident: ResidentId;
  readonly from: Instant;
  readonly until: Instant;
}

/** One functional place: capacity, privacy, entry list, offers and occupancy. */
export interface VillagePlaceRecord {
  readonly id: VillagePlaceId;
  readonly kind: PlaceKind;
  readonly privacy: PlacePrivacy;
  /** Maximum number of residents bound to the home and of simultaneous occupants. */
  readonly capacity: number;
  /** Residents allowed to enter; owning or residing does not add entry by itself. */
  readonly allowed: readonly ResidentId[];
  /** Offers in the order of PLACE_OFFER_KINDS, with the residents who know each one. */
  readonly offers: readonly PlaceOffer[];
  /** Active initial occupancy intervals, sorted by resident. */
  readonly occupancy: readonly PlaceOccupancy[];
}

/** A household and the place where its residents live. */
export interface HouseholdRecord {
  readonly id: HouseholdId;
  readonly home: VillagePlaceId;
}

/** An explicit parentage bond. The parentage graph must be acyclic. */
export interface KinshipBond {
  readonly kind: "PARENT";
  readonly parent: ResidentId;
  readonly child: ResidentId;
}

/** A residence bond: the resident lives in the household's home. */
export interface ResidenceBond {
  readonly resident: ResidentId;
  readonly household: HouseholdId;
}

/** An ownership bond: one resident owns one place in the simple foundation case. */
export interface OwnershipBond {
  readonly resident: ResidentId;
  readonly place: VillagePlaceId;
}

/** Canonical foundation document, validated by shape and then semantic checks. */
export interface VillageFoundation {
  readonly formatVersion: typeof FOUNDATION_FORMAT_VERSION;
  readonly calendar: CalendarSet;
  readonly identities: VillageIdentityRegistry;
  readonly households: readonly HouseholdRecord[];
  readonly places: readonly VillagePlaceRecord[];
  readonly kinship: readonly KinshipBond[];
  readonly residences: readonly ResidenceBond[];
  readonly ownerships: readonly OwnershipBond[];
}

/** Reference to the bond that caused a typed failure. */
export type FoundationBond =
  | { readonly kind: "PARENT"; readonly parent: ResidentId; readonly child: ResidentId }
  | {
      readonly kind: "HOUSEHOLD_HOME";
      readonly household: HouseholdId;
      readonly place: VillagePlaceId;
    }
  | { readonly kind: "RESIDENCE"; readonly resident: ResidentId; readonly household: HouseholdId }
  | { readonly kind: "OWNERSHIP"; readonly resident: ResidentId; readonly place: VillagePlaceId }
  | { readonly kind: "ACCESS"; readonly resident: ResidentId; readonly place: VillagePlaceId }
  | { readonly kind: "OCCUPANCY"; readonly resident: ResidentId; readonly place: VillagePlaceId }
  | {
      readonly kind: "OFFER_KNOWLEDGE";
      readonly resident: ResidentId;
      readonly place: VillagePlaceId;
      readonly offer: PlaceOfferKind;
    };

/** A typed foundation failure; expected failures are returned, never thrown. */
export interface FoundationError {
  readonly code: FoundationErrorCode;
  readonly field?: string;
  readonly bond?: FoundationBond;
  readonly resident?: ResidentId;
  readonly household?: HouseholdId;
  readonly place?: VillagePlaceId;
  readonly capacity?: number;
  readonly count?: number;
}

/** One active occupancy interval returned by a presence query. */
export interface ResidentPresence {
  readonly place: VillagePlaceId;
  readonly from: Instant;
  readonly until: Instant;
}

/** A request to move one resident to another household's address. */
export interface ResidenceMove {
  readonly resident: ResidentId;
  readonly household: HouseholdId;
}

/** The foundation after a residence change and the new residence bond. */
export interface ResidenceMoveResult {
  readonly foundation: VillageFoundation;
  readonly residence: ResidenceBond;
}
