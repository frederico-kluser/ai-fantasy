/**
 * Public entry of the village life-course contract (village.md §3.2 and §3.4,
 * ADR 0044, VID-01): life stages, care dependency, functional capabilities,
 * birth uncertainty and life-calendar events.
 */
export * from "./life-types.ts";
export { CARE_CAPABILITY_THRESHOLDS, LIFE_STEPS, careDependencyOf } from "./life-profile.ts";
export { advanceLife, createVillageLifeState, lifeAgeAt, lifePositionOf } from "./life-state.ts";
export { checkVillageLifeState } from "./life-check.ts";
export { lifeCalendarEvents } from "./life-events.ts";
export { parseVillageLifeState, villageLifeStateSchema } from "./life-schema.ts";
