/** Contracts of the one-time, synthetic founding cohort (VIL-01, ADR 0070). */
import type { VillageArchive } from "./archive-types.ts";
import type { DrawKey, DrawReceipt } from "./draws.ts";
import type { VillageFamily } from "./family-types.ts";
import type { PlaceOfferKind, VillageFoundation } from "./foundation-types.ts";
import type { VillageHousing } from "./housing-types.ts";
import type { HouseholdId, ResidentId, VillagePlaceId } from "./ids.ts";
import type { VillageLedger } from "./ledger-types.ts";
import type { VillageLifeState } from "./life-types.ts";
import type { VillageVisits } from "./visits-types.ts";

/** Civil age bounds in completed years. Both endpoints are included. */
interface AgeBounds {
  readonly min: number;
  readonly max: number;
}

/** All quotas, ranges, initial endowments and the opening key. */
export interface PopulationRequest {
  readonly formatVersion: 1;
  readonly population: number;
  readonly key: DrawKey;
  readonly households: number;
  readonly children: number;
  readonly parentsPerChild: 1 | 2;
  readonly homeCapacity: number;
  readonly adultAge: AgeBounds;
  readonly childAge: AgeBounds;
  readonly workers: number;
  readonly workshops: number;
  readonly placesPerWorkshop: number;
  readonly nameCount: number;
  readonly resources: {
    readonly cashPerHome: number;
    readonly cashSpread: number;
    readonly foodPerPerson: number;
    readonly waterPerPerson: number;
    readonly cashPerWorkshop: number;
    readonly grainPerWorkshop: number;
    readonly costPerHome: number;
  };
}

/** Snapshot at instant zero. The name id selects a presentation label. Only the resident id identifies a person. */
export interface Founder {
  readonly resident: ResidentId;
  readonly household: HouseholdId;
  readonly home: VillagePlaceId;
  readonly nameId: number;
  readonly age: number;
  readonly occupation: "CHILD" | "HOUSEHOLD" | "WORKER";
  readonly workplace: VillagePlaceId | null;
}

/** Full inspector document. The block follows all later descendants and branches. */
export interface VillagePopulation {
  readonly formatVersion: 1;
  readonly profile: 1;
  readonly engineVersion: string;
  readonly presetsVersion: string;
  readonly request: PopulationRequest;
  readonly block: string;
  readonly foundation: VillageFoundation;
  readonly life: VillageLifeState;
  readonly family: VillageFamily;
  readonly housing: VillageHousing;
  readonly ledger: VillageLedger;
  readonly visits: VillageVisits;
  readonly archive: VillageArchive;
  readonly people: readonly Founder[];
  readonly square: VillagePlaceId;
  readonly workshops: readonly VillagePlaceId[];
  /** Allocation, day of birth, label and household cash. VID-04 stores its own receipts. */
  readonly draws: readonly DrawReceipt[];
}

/** Initial copies only. Neither a roster nor diagnostic state is shared with the observer. */
export interface PopulationView {
  readonly self: Founder;
  readonly offers: readonly {
    readonly place: VillagePlaceId;
    readonly kind: PlaceOfferKind;
    readonly at: 0;
    readonly source: "FOUNDATION";
    readonly fidelity: 10000;
  }[];
}

/** No partial publication or correction of incompatible quotas. */
export interface PopulationError {
  readonly code:
    | "INVALID_REQUEST"
    | "FOUNDING_RANGE"
    | "INFEASIBLE_KINSHIP"
    | "INSUFFICIENT_HOUSING"
    | "INSUFFICIENT_WORKERS"
    | "INSUFFICIENT_JOBS"
    | "INVALID_RESOURCES"
    | "INVALID_DRAW"
    | "INVALID_FOUNDATION"
    | "INVALID_LIFE"
    | "INVALID_FAMILY"
    | "INVALID_HOUSING"
    | "INVALID_LEDGER"
    | "OPENING_MISMATCH"
    | "UNKNOWN_RESIDENT"
    | "INVALID_CENSUS"
    | "DUPLICATE_FACT"
    | "OUTSIDE_WINDOW"
    | "INVALID_FLOW"
    | "EXPOSURE_OVERFLOW";
  readonly fact?: number;
  readonly resident?: number;
  readonly field?: string;
}

/** Whole person-days and exact residual seconds for a single population. */
export interface PopulationExposure {
  readonly count: number;
  readonly peak: number;
  readonly personSeconds: number;
  readonly personDays: number;
  readonly remainderSeconds: number;
}

/** Observation of the full prefix, including facts exactly at the closing instant. */
export interface PopulationCensus {
  readonly block: string;
  readonly until: number;
  readonly births: number;
  readonly deaths: number;
  readonly entries: number;
  readonly exits: number;
  readonly residents: PopulationExposure;
  readonly present: PopulationExposure;
  readonly transit: PopulationExposure;
  readonly visitors: PopulationExposure;
}
