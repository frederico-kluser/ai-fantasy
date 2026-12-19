/**
 * Pure read queries over a validated foundation (ADR 0040, LAR-01). Presence,
 * residence, ownership, entry permission, offers and knowledge stay separate;
 * an unknown resident or place reads as absent without throwing.
 */
import type { Instant } from "./calendar.ts";
import type {
  PlaceOccupancy,
  PlaceOfferKind,
  ResidentPresence,
  VillageFoundation,
  VillagePlaceRecord,
} from "./foundation-types.ts";
import type { ResidentId, VillagePlaceId } from "./ids.ts";

function placeOf(
  foundation: VillageFoundation,
  place: VillagePlaceId,
): VillagePlaceRecord | undefined {
  return foundation.places.find((candidate) => candidate.id === place);
}

function activeAt(entry: PlaceOccupancy, at: Instant): boolean {
  return entry.from <= at && at < entry.until;
}

/** Residents present at a place at an instant, in ascending id order. */
export function presentResidentsAt(
  foundation: VillageFoundation,
  place: VillagePlaceId,
  at: Instant,
): readonly ResidentId[] {
  const record = placeOf(foundation, place);
  if (record === undefined) return [];
  return record.occupancy
    .filter((entry) => activeAt(entry, at))
    .map((entry) => entry.resident)
    .sort((first, second) => first - second);
}

/** The active presence interval of one resident at an instant, or null when absent. */
export function presenceOfResident(
  foundation: VillageFoundation,
  resident: ResidentId,
  at: Instant,
): ResidentPresence | null {
  for (const place of foundation.places) {
    for (const entry of place.occupancy) {
      if (entry.resident === resident && activeAt(entry, at)) {
        return { place: place.id, from: entry.from, until: entry.until };
      }
    }
  }
  return null;
}

/** The home place of the resident's household, or null when the resident has no residence. */
export function residenceOfResident(
  foundation: VillageFoundation,
  resident: ResidentId,
): VillagePlaceId | null {
  const bond = foundation.residences.find((candidate) => candidate.resident === resident);
  if (bond === undefined) return null;
  const household = foundation.households.find((candidate) => candidate.id === bond.household);
  return household?.home ?? null;
}

/** Places owned by a resident, in ascending place id order. */
export function ownedPlacesOfResident(
  foundation: VillageFoundation,
  resident: ResidentId,
): readonly VillagePlaceId[] {
  return foundation.ownerships
    .filter((bond) => bond.resident === resident)
    .map((bond) => bond.place)
    .sort((first, second) => first - second);
}

/** Whether the resident is on the explicit entry list of the place. */
export function canEnterPlace(
  foundation: VillageFoundation,
  resident: ResidentId,
  place: VillagePlaceId,
): boolean {
  return placeOf(foundation, place)?.allowed.includes(resident) ?? false;
}

/** Whether the resident knows an offer declared by the place. */
export function knowsPlaceOffer(
  foundation: VillageFoundation,
  resident: ResidentId,
  place: VillagePlaceId,
  offer: PlaceOfferKind,
): boolean {
  const record = placeOf(foundation, place);
  const declared = record?.offers.find((candidate) => candidate.kind === offer);
  return declared?.knownBy.includes(resident) ?? false;
}
