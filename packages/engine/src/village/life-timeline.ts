/**
 * Transitions and expected timelines of a dated resident (ADR 0044, VID-01).
 * A transition happens at the first second of the observed birthday of its age
 * threshold (TEM-01 `birthdayInYear`), so a suppressed date or a calendar
 * reform follows the declared civil rule. The transition key is the step index
 * of the profile, applied at most once per resident.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { dateOfInstant, type CalendarSet, type Instant } from "./calendar.ts";
import { ageInYears, birthdayInYear } from "./events.ts";
import type { ResidentId } from "./ids.ts";
import { birthDateCertainty, knownBirthInstant } from "./life-birth.ts";
import { fromAgeOfStep, positionAtStep, stepIndexAtAge } from "./life-profile.ts";
import { lifeFailure, timeFailure } from "./life-shared.ts";
import type { LifeBirth, LifeError, LifePosition, LifeTransition } from "./life-types.ts";

/** A dated resident's timeline up to a closed instant. */
export interface LifeTimeline {
  readonly position: LifePosition;
  readonly transitions: readonly LifeTransition[];
}

function birthDateYear(
  calendar: CalendarSet,
  birthInstant: Instant,
  resident: ResidentId,
): Result<number, LifeError> {
  const date = dateOfInstant(calendar, birthInstant);
  return date.ok ? ok(date.value.year) : err(timeFailure(date.error, resident));
}

/**
 * Builds the transition to `stepIndex` at the observed birthday of its age
 * threshold. The resident must have a dated birth record.
 */
export function transitionAtStep(
  calendar: CalendarSet,
  resident: ResidentId,
  birth: LifeBirth,
  stepIndex: number,
): Result<LifeTransition, LifeError> {
  const birthInstant = knownBirthInstant(birth);
  const certainty = birthDateCertainty(birth);
  if (birthInstant === null || certainty === null) {
    return err(lifeFailure("INVALID_BIRTH", { resident, field: "birth" }));
  }
  const year = birthDateYear(calendar, birthInstant, resident);
  if (!year.ok) return year;
  const targetYear = year.value + fromAgeOfStep(stepIndex);
  const birthday = birthdayInYear(calendar, birthInstant, resident, targetYear);
  if (!birthday.ok) return err(timeFailure(birthday.error, resident));
  if (birthday.value === null) {
    return err(lifeFailure("INVALID_LIFE_STATE", { resident, step: stepIndex, field: "birth" }));
  }
  const position = positionAtStep(stepIndex);
  return ok({
    ...position,
    effectiveAt: birthday.value.instant,
    certainty,
  });
}

function transitionsBetween(
  calendar: CalendarSet,
  resident: ResidentId,
  birth: LifeBirth,
  initialStep: number,
  endStep: number,
): Result<readonly LifeTransition[], LifeError> {
  const transitions: LifeTransition[] = [];
  for (let step = initialStep + 1; step <= endStep; step += 1) {
    const transition = transitionAtStep(calendar, resident, birth, step);
    if (!transition.ok) return transition;
    transitions.push(transition.value);
  }
  return ok(transitions);
}

/**
 * Recomputes the canonical timeline of a dated resident between creation
 * (`since`) and the closed `instant`: initial position at entry or birth, transitions
 * of every step whose observed birthday falls in `(since, instant]` and the
 * final position. A missing or repeated transition is diagnosed by comparison.
 */
export function expectedTimeline(
  calendar: CalendarSet,
  resident: ResidentId,
  birth: LifeBirth,
  range: { readonly since: Instant; readonly instant: Instant },
): Result<LifeTimeline, LifeError> {
  const birthInstant = knownBirthInstant(birth);
  if (birthInstant === null) {
    return err(lifeFailure("INVALID_BIRTH", { resident, field: "birth" }));
  }
  if (range.since > range.instant) {
    return err(lifeFailure("INVALID_LIFE_STATE", { resident, field: "range" }));
  }
  const entered = birthInstant > range.since ? birthInstant : range.since;
  const startAge = ageInYears(calendar, birthInstant, entered);
  if (!startAge.ok) return err(timeFailure(startAge.error, resident));
  const endAge = ageInYears(calendar, birthInstant, range.instant);
  if (!endAge.ok) return err(timeFailure(endAge.error, resident));
  const initialStep = stepIndexAtAge(startAge.value);
  const endStep = stepIndexAtAge(endAge.value);
  if (endStep < initialStep) {
    return err(lifeFailure("INVALID_LIFE_STATE", { resident, field: "age" }));
  }
  const transitions = transitionsBetween(calendar, resident, birth, initialStep, endStep);
  if (!transitions.ok) return transitions;
  return ok({
    position: positionAtStep(endStep),
    transitions: transitions.value,
  });
}
