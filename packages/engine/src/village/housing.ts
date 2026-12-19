/**
 * Public entry of the village housing-rights contract (village.md §3.2, §3.4
 * and §8; ADR 0048, LAR-05): exclusive titles, independent use, possession and
 * occupancy rights, invitations, moves with dependents, voluntary exits,
 * evictions, title transfers that preserve valid rights, and notices that keep
 * effective dates apart from the dates residents learned of them.
 */
export * from "./housing-types.ts";
export { createVillageHousing } from "./housing-state.ts";
export { checkHousingOpeningShape, checkVillageHousing } from "./housing-check.ts";
export {
  parseVillageHousing,
  parseVillageHousingOpening,
  villageHousingOpeningSchema,
  villageHousingSchema,
} from "./housing-schema.ts";
export { grantHousingRight, recordHousingNotice, transferHousingTitle } from "./housing-rights.ts";
export { moveWithDependents } from "./housing-occupancy.ts";
export { evictResident, exitHousing } from "./housing-eviction.ts";
export {
  houseSummary,
  housingSituation,
  noticesOfResident,
  occupancyTransitionsOf,
  rightsAt,
  rightsChainOfPlace,
  rightsInPeriod,
  rightsOfResident,
  transitionsInPeriod,
} from "./housing-query.ts";
