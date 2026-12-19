/**
 * Public entry of the village foundation contract (village.md §3.2 and §7,
 * ADR 0040, LAR-01): residents, households, functional places and their
 * explicit bonds. The operations are pure value functions over validated
 * integers; file persistence and presentation belong to the server and later
 * tasks.
 */
export * from "./foundation-types.ts";
export { checkVillageFoundation } from "./foundation-check.ts";
export {
  canEnterPlace,
  knowsPlaceOffer,
  ownedPlacesOfResident,
  presenceOfResident,
  presentResidentsAt,
  residenceOfResident,
} from "./foundation-query.ts";
export { moveResidence } from "./foundation-move.ts";
