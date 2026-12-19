/**
 * Public API of the village advance (village.md §3.4 and §8, ADR 0038, TEM-05):
 * the pure advance to a target instant, passive counters with exact division
 * remainders, and operator pause. The types live in `advance-types.ts`, the
 * counter arithmetic in `advance-counters.ts`, the closed state in
 * `advance-state.ts` and the wake loop in `advance-run.ts`.
 */
export { advanceVillage } from "./advance-run.ts";
export { createVillageAdvanceState, setOperatorPause } from "./advance-state.ts";
export { createPassiveCounter } from "./advance-counters.ts";
export type {
  PassiveCounter,
  PassiveCounterId,
  PassiveThreshold,
  PassiveThresholdDirection,
  ThresholdCrossing,
  VillageAdvanceError,
  VillageAdvanceErrorCode,
  VillageAdvanceFoundation,
  VillageAdvanceOptions,
  VillageAdvanceOutcome,
  VillageAdvanceRecord,
  VillageAdvanceResult,
  VillageAdvanceState,
  VillageAdvanceWake,
  VillageDecision,
  VillageRule,
  VillageRuleView,
} from "./advance-types.ts";
