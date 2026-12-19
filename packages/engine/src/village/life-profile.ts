/**
 * Age-step scenario of the village life course (ADR 0044, VID-01). The table
 * is a documented simulation hypothesis: age thresholds, functional capability
 * steps and care dependency are synthetic calibration candidates, not clinical
 * parameters, organ simulation or measured historical rates. The origin and
 * limits of each parameter group are in village-life-stages.md §4.
 */
import { toBp } from "../domain/bp.ts";
import { itemAt } from "../domain/lookup.ts";
import type {
  CareDependency,
  FunctionalCapabilities,
  LifePosition,
  LifeStep,
} from "./life-types.ts";

/** Capability boundaries that turn functional capacity into care dependency. */
export const CARE_CAPABILITY_THRESHOLDS = {
  fullBelow: { selfCare: 3000, mobility: 3000 },
  partialBelow: { selfCare: 8000, mobility: 7000 },
} as const;

/** How much care a resident needs for the given functional capabilities. */
export function careDependencyOf(capabilities: FunctionalCapabilities): CareDependency {
  const { fullBelow, partialBelow } = CARE_CAPABILITY_THRESHOLDS;
  if (capabilities.selfCare < fullBelow.selfCare || capabilities.mobility < fullBelow.mobility) {
    return "FULL";
  }
  if (
    capabilities.selfCare < partialBelow.selfCare ||
    capabilities.mobility < partialBelow.mobility
  ) {
    return "PARTIAL";
  }
  return "NONE";
}

function capabilities(selfCare: number, mobility: number, work: number, cognition: number) {
  return {
    selfCare: toBp(selfCare),
    mobility: toBp(mobility),
    work: toBp(work),
    cognition: toBp(cognition),
  } satisfies FunctionalCapabilities;
}

/**
 * The age steps of profile 1. Each transition happens at the first observed
 * birthday of `fromAge` (TEM-01), so the steps are ordered by completed years
 * and the last one persists beyond its threshold.
 */
export const LIFE_STEPS: readonly LifeStep[] = [
  { fromAge: 0, stage: "INFANT", capabilities: capabilities(0, 0, 0, 1000) },
  { fromAge: 1, stage: "CHILD", capabilities: capabilities(1500, 3500, 0, 2500) },
  { fromAge: 2, stage: "CHILD", capabilities: capabilities(3500, 6000, 0, 4500) },
  { fromAge: 6, stage: "CHILD", capabilities: capabilities(6000, 9000, 1000, 6500) },
  { fromAge: 12, stage: "CHILD", capabilities: capabilities(7500, 10_000, 2000, 7500) },
  { fromAge: 13, stage: "ADOLESCENT", capabilities: capabilities(8000, 10_000, 3000, 8000) },
  { fromAge: 16, stage: "ADOLESCENT", capabilities: capabilities(9000, 10_000, 5000, 9000) },
  { fromAge: 18, stage: "ADULT", capabilities: capabilities(10_000, 10_000, 8000, 10_000) },
  { fromAge: 25, stage: "ADULT", capabilities: capabilities(10_000, 10_000, 10_000, 10_000) },
  { fromAge: 50, stage: "ADULT", capabilities: capabilities(10_000, 9800, 9500, 10_000) },
  { fromAge: 65, stage: "ELDER", capabilities: capabilities(9500, 9000, 5000, 9500) },
  { fromAge: 70, stage: "ELDER", capabilities: capabilities(9000, 8000, 2000, 9000) },
  { fromAge: 75, stage: "ELDER", capabilities: capabilities(7500, 6500, 0, 8500) },
  { fromAge: 80, stage: "ELDER", capabilities: capabilities(5000, 4000, 0, 8000) },
  { fromAge: 85, stage: "ELDER", capabilities: capabilities(2500, 2000, 0, 7000) },
  { fromAge: 90, stage: "ELDER", capabilities: capabilities(1000, 1000, 0, 6000) },
];

/** Index of the step in force at a completed age in civil years (non-negative). */
export function stepIndexAtAge(age: number): number {
  if (!Number.isSafeInteger(age) || age < 0) {
    throw new RangeError(`age ${age} is not a completed non-negative civil age`);
  }
  let index = 0;
  for (const [step, definition] of LIFE_STEPS.entries()) {
    if (definition.fromAge > age) break;
    index = step;
  }
  return index;
}

/** Whether two functional capability records hold the same integer scores. */
export function sameCapabilities(
  first: FunctionalCapabilities,
  second: FunctionalCapabilities,
): boolean {
  return (
    first.selfCare === second.selfCare &&
    first.mobility === second.mobility &&
    first.work === second.work &&
    first.cognition === second.cognition
  );
}

/** The stored position of a scenario step; the index must exist. */
export function positionAtStep(step: number): LifePosition {
  const definition = itemAt(LIFE_STEPS, step);
  return {
    step,
    stage: definition.stage,
    care: careDependencyOf(definition.capabilities),
    capabilities: definition.capabilities,
  };
}

/** The stored position derived from a completed civil age. */
export function positionAtAge(age: number): LifePosition {
  return positionAtStep(stepIndexAtAge(age));
}

/** Whether `position` is exactly one of the scenario's stored positions. */
export function validPosition(position: LifePosition): boolean {
  if (!Number.isSafeInteger(position.step) || position.step < 0) return false;
  const definition = LIFE_STEPS[position.step];
  if (definition === undefined) return false;
  return (
    position.stage === definition.stage &&
    position.care === careDependencyOf(definition.capabilities) &&
    sameCapabilities(position.capabilities, definition.capabilities)
  );
}

/** Age at which a scenario step starts. */
export function fromAgeOfStep(step: number): number {
  return itemAt(LIFE_STEPS, step).fromAge;
}

/** Number of steps in the current scenario profile. */
export function lifeStepCount(): number {
  return LIFE_STEPS.length;
}
