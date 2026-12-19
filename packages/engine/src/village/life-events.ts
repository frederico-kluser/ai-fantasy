/**
 * Life-calendar events of the village state (ADR 0044, VID-01): observed
 * birthdays from TEM-01 and the future functional transitions of dated
 * residents, in canonical order. Events begin after the closed state instant;
 * an encounter is lateral and never pauses or duplicates a birthday transition.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { dateOfInstant, type CalendarSet, type Instant } from "./calendar.ts";
import { birthdayInYear } from "./events.ts";
import { birthDateCertainty, knownBirthInstant } from "./life-birth.ts";
import { checkVillageLifeState } from "./life-check.ts";
import { lifeStepCount } from "./life-profile.ts";
import { transitionAtStep } from "./life-timeline.ts";
import { lifeFailure, timeFailure } from "./life-shared.ts";
import type { ResidentId } from "./ids.ts";
import type {
  BirthdayLifeEvent,
  LifeBirth,
  LifeCalendarEvent,
  LifeDateCertainty,
  LifeError,
  LifeTransition,
  ResidentLife,
  TransitionLifeEvent,
  VillageLifeState,
} from "./life-types.ts";

interface EventRange {
  readonly from: Instant;
  readonly to: Instant;
}

function calendarYears(
  calendar: CalendarSet,
  range: EventRange,
  resident: ResidentId,
): Result<{ readonly from: number; readonly to: number }, LifeError> {
  const fromDate = dateOfInstant(calendar, range.from);
  if (!fromDate.ok) return err(timeFailure(fromDate.error, resident));
  const toDate = dateOfInstant(calendar, range.to);
  if (!toDate.ok) return err(timeFailure(toDate.error, resident));
  return ok({ from: fromDate.value.year, to: toDate.value.year });
}

function birthdayEvent(
  calendar: CalendarSet,
  resident: ResidentId,
  birthInstant: Instant,
  request: {
    readonly year: number;
    readonly certainty: LifeDateCertainty;
    readonly range: EventRange;
  },
): Result<BirthdayLifeEvent | null, LifeError> {
  const birthday = birthdayInYear(calendar, birthInstant, resident, request.year);
  if (!birthday.ok) return err(timeFailure(birthday.error, resident));
  const occurrence = birthday.value;
  if (occurrence === null) return ok(null);
  if (occurrence.instant <= request.range.from || occurrence.instant > request.range.to) {
    return ok(null);
  }
  return ok({
    kind: "BIRTHDAY",
    resident,
    year: occurrence.year,
    date: occurrence.date,
    instant: occurrence.instant,
    suppressed: occurrence.suppressed,
    certainty: request.certainty,
  });
}

function birthdayEvents(
  calendar: CalendarSet,
  resident: ResidentId,
  birth: LifeBirth,
  certainty: LifeDateCertainty,
  range: EventRange,
): Result<readonly BirthdayLifeEvent[], LifeError> {
  const birthInstant = knownBirthInstant(birth);
  if (birthInstant === null) return ok([]);
  const birthDate = dateOfInstant(calendar, birthInstant);
  if (!birthDate.ok) return err(timeFailure(birthDate.error, resident));
  const years = calendarYears(calendar, range, resident);
  if (!years.ok) return years;
  const events: BirthdayLifeEvent[] = [];
  const startYear = Math.max(birthDate.value.year + 1, years.value.from);
  for (let year = startYear; year <= years.value.to; year += 1) {
    const event = birthdayEvent(calendar, resident, birthInstant, { year, certainty, range });
    if (!event.ok) return event;
    if (event.value !== null) events.push(event.value);
  }
  return ok(events);
}

function transitionEvent(resident: ResidentId, transition: LifeTransition): TransitionLifeEvent {
  return {
    kind: "TRANSITION",
    resident,
    step: transition.step,
    instant: transition.effectiveAt,
    stage: transition.stage,
    care: transition.care,
    capabilities: transition.capabilities,
    certainty: transition.certainty,
  };
}

function transitionEvents(
  calendar: CalendarSet,
  resident: ResidentLife,
  range: EventRange,
): Result<readonly TransitionLifeEvent[], LifeError> {
  const events: TransitionLifeEvent[] = [];
  for (let step = resident.position.step + 1; step < lifeStepCount(); step += 1) {
    const transition = transitionAtStep(calendar, resident.resident, resident.birth, step);
    if (!transition.ok) return transition;
    const instant = transition.value.effectiveAt;
    if (instant <= range.from || instant > range.to) continue;
    events.push(transitionEvent(resident.resident, transition.value));
  }
  return ok(events);
}

function compareNumbers(first: number, second: number): number {
  if (first === second) return 0;
  return first < second ? -1 : 1;
}

function eventKindRank(event: LifeCalendarEvent): number {
  return event.kind === "BIRTHDAY" ? 0 : 1;
}

function eventDetail(event: LifeCalendarEvent): number {
  return event.kind === "BIRTHDAY" ? event.year : event.step;
}

function compareLifeEvents(first: LifeCalendarEvent, second: LifeCalendarEvent): number {
  const instant = compareNumbers(first.instant, second.instant);
  if (instant !== 0) return instant;
  const resident = compareNumbers(first.resident, second.resident);
  if (resident !== 0) return resident;
  const kind = compareNumbers(eventKindRank(first), eventKindRank(second));
  if (kind !== 0) return kind;
  return compareNumbers(eventDetail(first), eventDetail(second));
}

function residentEvents(
  calendar: CalendarSet,
  resident: ResidentLife,
  range: EventRange,
): Result<readonly LifeCalendarEvent[], LifeError> {
  if (resident.birth.certainty === "UNKNOWN") return ok([]);
  const certainty = birthDateCertainty(resident.birth);
  if (certainty === null) return ok([]);
  const birthdays = birthdayEvents(calendar, resident.resident, resident.birth, certainty, range);
  if (!birthdays.ok) return birthdays;
  const transitions = transitionEvents(calendar, resident, range);
  if (!transitions.ok) return transitions;
  return ok([...birthdays.value, ...transitions.value]);
}

/**
 * Lists the pending life-calendar events in `(from, to]`, both instants at or
 * after the closed state instant. Birthdays follow TEM-01 (including suppressed
 * dates and reforms) and transitions follow the stored scenario profile; an
 * approximate birth marks both with `APPROXIMATE`. The order is instant,
 * resident, event kind (birthday before transition) and year or step.
 */
export function lifeCalendarEvents(
  state: VillageLifeState,
  from: Instant,
  to: Instant,
): Result<readonly LifeCalendarEvent[], LifeError> {
  if (!Number.isSafeInteger(from) || !Number.isSafeInteger(to)) {
    return err(lifeFailure("INVALID_INSTANT", { instant: from, target: to }));
  }
  if (from > to) return err(lifeFailure("INVALID_RANGE", { instant: from, target: to }));
  const checked = checkVillageLifeState(state);
  if (!checked.ok) return checked;
  if (from < state.instant) {
    return err(lifeFailure("PAST_INSTANT", { instant: state.instant, target: from }));
  }
  const events: LifeCalendarEvent[] = [];
  for (const resident of state.residents) {
    const residentList = residentEvents(state.calendar, resident, { from, to });
    if (!residentList.ok) return residentList;
    events.push(...residentList.value);
  }
  return ok([...events].sort(compareLifeEvents));
}
