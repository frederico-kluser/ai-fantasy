/**
 * Small shared helpers of the village foundation (ADR 0040, LAR-01): typed
 * failures and the existence checks every initial bond passes before a
 * foundation is accepted.
 */
import type { CampaignEpoch } from "./calendar.ts";
import type {
  FoundationError,
  FoundationErrorCode,
  VillageFoundation,
} from "./foundation-types.ts";
import type { HouseholdId, ResidentId, VillagePlaceId } from "./ids.ts";

/** Builds an expected foundation failure without repeating the code field. */
export function foundationFailure(
  code: FoundationErrorCode,
  details: Omit<FoundationError, "code"> = {},
): FoundationError {
  return { code, ...details };
}

/** Whether the identity registry contains the resident id. */
export function residentExists(foundation: VillageFoundation, resident: ResidentId): boolean {
  return (
    Number.isSafeInteger(resident) && resident >= 0 && resident < foundation.identities.nextResident
  );
}

/** Whether the identity registry contains the household id. */
export function householdExists(foundation: VillageFoundation, household: HouseholdId): boolean {
  return (
    Number.isSafeInteger(household) &&
    household >= 0 &&
    household < foundation.identities.nextHousehold
  );
}

/** Whether the identity registry contains the place id. */
export function placeExists(foundation: VillageFoundation, place: VillagePlaceId): boolean {
  return Number.isSafeInteger(place) && place >= 0 && place < foundation.identities.nextPlace;
}

/** Whether two campaign epochs declare the same date and calendar version. */
export function sameEpoch(first: CampaignEpoch, second: CampaignEpoch): boolean {
  return (
    first.calendarVersion === second.calendarVersion &&
    first.date.year === second.date.year &&
    first.date.month === second.date.month &&
    first.date.day === second.date.day
  );
}
