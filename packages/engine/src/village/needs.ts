/** Public functional needs and interruption calendar (VID-02, ADR 0053). */
export { createVillageNeeds } from "./needs-open.ts";
export { startVillageActivity } from "./needs-start.ts";
export { nextNeedsWake } from "./needs-clock.ts";
export { advanceVillageNeeds } from "./needs-run.ts";
export type { NeedsActivityRequest, NeedsOpeningRequest } from "./needs-schema.ts";
export type {
  ActiveNeedsInterval,
  NeedsConsumption,
  NeedsHistoryEntry,
  NeedsResult,
  NeedsWake,
  NeedValues,
  VillageNeed,
  VillageNeedsContext,
  VillageNeedsError,
  VillageNeedsState,
} from "./needs-types.ts";
