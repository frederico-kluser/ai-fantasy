/**
 * Semantic validation of the village life state (ADR 0044, VID-01). The shape
 * is checked by the schema; here the calendar, the canonical resident order,
 * the birth records and imputations, the stored positions and the single
 * transition of each step are checked against the calendar rules themselves.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { checkCalendarSet } from "./calendar-check.ts";
import type { CalendarSet, Instant } from "./calendar.ts";
import { birthDateCertainty, validStoredBirth } from "./life-birth.ts";
import { expectedTimeline } from "./life-timeline.ts";
import { sameCapabilities, validPosition } from "./life-profile.ts";
import { lifeFailure } from "./life-shared.ts";
import {
  type LifeError,
  type LifeTransition,
  type ResidentLife,
  type VillageLifeState,
} from "./life-types.ts";

function stateHeaderProblem(state: VillageLifeState): LifeError | null {
  if (!Number.isSafeInteger(state.since) || !Number.isSafeInteger(state.instant)) {
    return lifeFailure("INVALID_LIFE_STATE", { field: "instant" });
  }
  if (state.since > state.instant) {
    return lifeFailure("INVALID_LIFE_STATE", { field: "since" });
  }
  if (!checkCalendarSet(state.calendar).ok) {
    return lifeFailure("INVALID_CALENDAR", { field: "calendar" });
  }
  return null;
}

function transitionMatches(actual: LifeTransition, expected: LifeTransition): boolean {
  return (
    actual.step === expected.step &&
    actual.effectiveAt === expected.effectiveAt &&
    actual.stage === expected.stage &&
    actual.care === expected.care &&
    actual.certainty === expected.certainty &&
    sameCapabilities(actual.capabilities, expected.capabilities)
  );
}

function transitionsMatch(
  actual: readonly LifeTransition[],
  expected: readonly LifeTransition[],
): boolean {
  if (actual.length !== expected.length) return false;
  return actual.every((transition, index) => {
    const expectedTransition = expected[index];
    return expectedTransition !== undefined && transitionMatches(transition, expectedTransition);
  });
}

function datedResidentProblem(
  calendar: CalendarSet,
  interval: { readonly since: Instant; readonly instant: Instant },
  resident: ResidentLife,
): LifeError | null {
  const certainty = birthDateCertainty(resident.birth);
  const expected = expectedTimeline(calendar, resident.resident, resident.birth, interval);
  if (!expected.ok) return expected.error;
  if (expected.value.position.step !== resident.position.step) {
    return lifeFailure("INVALID_LIFE_STATE", {
      resident: resident.resident,
      field: "position",
    });
  }
  if (!validPosition(resident.position)) {
    return lifeFailure("INVALID_LIFE_STATE", {
      resident: resident.resident,
      field: "position",
    });
  }
  if (certainty === null) {
    return lifeFailure("INVALID_LIFE_STATE", {
      resident: resident.resident,
      field: "certainty",
    });
  }
  return transitionsMatch(resident.transitions, expected.value.transitions)
    ? null
    : lifeFailure("INVALID_LIFE_STATE", { resident: resident.resident, field: "transitions" });
}

function residentProblem(
  calendar: CalendarSet,
  state: VillageLifeState,
  resident: ResidentLife,
): LifeError | null {
  if (!validStoredBirth(resident.birth)) {
    return lifeFailure("INVALID_LIFE_STATE", {
      resident: resident.resident,
      field: "birth",
    });
  }
  if (!validPosition(resident.position)) {
    return lifeFailure("INVALID_LIFE_STATE", {
      resident: resident.resident,
      field: "position",
    });
  }
  if (resident.birth.certainty === "UNKNOWN") {
    return resident.transitions.length === 0
      ? null
      : lifeFailure("INVALID_LIFE_STATE", {
          resident: resident.resident,
          field: "transitions",
        });
  }
  return datedResidentProblem(calendar, { since: state.since, instant: state.instant }, resident);
}

function residentsProblem(calendar: CalendarSet, state: VillageLifeState): LifeError | null {
  for (const [index, resident] of state.residents.entries()) {
    if (resident.resident !== index) {
      return lifeFailure("INVALID_LIFE_STATE", { field: "residents" });
    }
    const problem = residentProblem(calendar, state, resident);
    if (problem !== null) return problem;
  }
  return null;
}

/**
 * Checks the canonical life state: header and calendar, the stored position
 * of every resident, the birth record and imputation, and the unique sequence
 * of transitions the civil calendar attributes to each step.
 */
export function checkVillageLifeState(
  state: VillageLifeState,
): Result<VillageLifeState, LifeError> {
  const problem = stateHeaderProblem(state) ?? residentsProblem(state.calendar, state);
  return problem === null ? ok(state) : err(problem);
}
