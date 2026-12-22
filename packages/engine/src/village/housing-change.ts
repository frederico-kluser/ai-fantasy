/**
 * Pure application of one housing transition (ADR 0048, LAR-05). The candidate
 * state is checked against the foundation before it is returned; a refusal
 * leaves the input state untouched and never publishes a partial change.
 */
import { ok, type Result } from "../domain/result.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import { checkVillageHousing } from "./housing-check.ts";
import { insertTransition } from "./housing-shared.ts";
import type {
  HousingChange,
  HousingEndCause,
  HousingError,
  HousingRight,
  HousingTransition,
  VillageHousing,
} from "./housing-types.ts";

/** Returns the right with its recorded end and never mutates the input. */
export function endHousingRight(
  right: HousingRight,
  fact: HousingTransition["fact"],
  cause: HousingEndCause,
  at: HousingTransition["effectiveAt"],
): HousingRight {
  return { ...right, end: { cause, at, fact } };
}

/**
 * Appends one transition to a candidate state and runs the full check. The
 * accepted state and transition are returned together; otherwise the typed
 * failure wins and the previous housing is intact.
 */
export function housingChange(
  foundation: VillageFoundation,
  housing: VillageHousing,
  rights: readonly HousingRight[],
  transition: HousingTransition,
  nextRight: number,
): Result<HousingChange, HousingError> {
  const candidate: VillageHousing = {
    ...housing,
    rights,
    transitions: insertTransition(housing.transitions, transition),
    nextRight,
  };
  const checked = checkVillageHousing(foundation, candidate);
  return checked.ok ? ok({ housing: checked.value, transition }) : checked;
}
