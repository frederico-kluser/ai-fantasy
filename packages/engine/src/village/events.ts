/**
 * Birthdays, chronological ages, contractual due dates and single processing of
 * occurrences (village.md §3.4, ADR 0034, TEM-01). A birthday stays tied to the
 * original birth instants and is resolved in the calendar in force for its
 * nominal year; a deadline keeps the calendar table in force when it was made.
 * Processing an occurrence is recorded by its stable key, never by its date, so
 * a reform or a resume cannot process the same birthday or deadline twice.
 */
import { compareIds } from "../domain/ids.ts";
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Result } from "../domain/result.ts";
import {
  compareCivilDates,
  dateInLayout,
  dateOfInstant,
  dateOfOrdinal,
  firstOrdinalAtOrAfterYear,
  instantOfDay,
  layoutOf,
  ordinalOf,
  startDayOf,
  validDateShape,
  versionAtInstant,
  type CalendarSet,
  type CalendarVersion,
  type CalendarVersionId,
  type CivilDate,
  type Instant,
  type MonthLayout,
  type TimeError,
} from "./calendar.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";

/** A year's portion inside one calendar version, as ordinals of that table. */
interface YearPortion {
  readonly version: CalendarVersion;
  readonly startDay: number;
  readonly anchorOrdinal: number;
  readonly layout: MonthLayout;
  readonly firstOrdinal: number;
  readonly lastOrdinal: number;
}

/** A resolved day: its date, version and ordinal inside that version. */
interface ResolvedDay {
  readonly version: CalendarVersion;
  readonly startDay: number;
  readonly anchorOrdinal: number;
  readonly ordinal: number;
  readonly date: CivilDate;
}

interface ResolvedOccurrence extends ResolvedDay {
  readonly suppressed: boolean;
}

function yearStartOrdinal(layout: MonthLayout, year: number): number | null {
  const start = (year - 1) * layout.yearDays;
  return Number.isSafeInteger(start) ? start : null;
}

function versionCoverage(
  calendar: CalendarSet,
  index: number,
  anchorOrdinal: number,
): { readonly lower: number | null; readonly upper: number | null } | null {
  const version = itemAt(calendar.versions, index);
  const next = calendar.versions[index + 1];
  const upper =
    next === undefined ? null : anchorOrdinal + (startDayOf(next) - startDayOf(version));
  if (upper !== null && !Number.isSafeInteger(upper)) return null;
  return { lower: index > 0 ? anchorOrdinal : null, upper };
}

function layoutAndAnchor(version: CalendarVersion): {
  readonly layout: MonthLayout;
  readonly anchorOrdinal: number;
} | null {
  const layout = layoutOf(version.months);
  if (layout === null) return null;
  const anchorOrdinal = ordinalOf(layout, version.anchor);
  return anchorOrdinal === null ? null : { layout, anchorOrdinal };
}

function yearPortion(calendar: CalendarSet, index: number, year: number): YearPortion | null {
  const version = itemAt(calendar.versions, index);
  const geometry = layoutAndAnchor(version);
  if (geometry === null) return null;
  const { layout, anchorOrdinal } = geometry;
  const yearStart = yearStartOrdinal(layout, year);
  if (yearStart === null) return null;
  const coverage = versionCoverage(calendar, index, anchorOrdinal);
  const yearEnd = yearStart + layout.yearDays;
  if (coverage === null || !Number.isSafeInteger(yearEnd)) return null;
  const firstOrdinal = coverage.lower === null ? yearStart : Math.max(yearStart, coverage.lower);
  const lastExclusive = coverage.upper === null ? yearEnd : Math.min(yearEnd, coverage.upper);
  if (firstOrdinal >= lastExclusive) return null;
  return {
    version,
    startDay: startDayOf(version),
    anchorOrdinal,
    layout,
    firstOrdinal,
    lastOrdinal: lastExclusive - 1,
  };
}

function resolveDay(portion: YearPortion, ordinal: number): ResolvedDay | null {
  const date = dateOfOrdinal(portion.layout, ordinal);
  if (date === null) return null;
  return {
    version: portion.version,
    startDay: portion.startDay,
    anchorOrdinal: portion.anchorOrdinal,
    ordinal,
    date,
  };
}

function candidateOrdinal(
  portion: YearPortion,
  firstDate: CivilDate,
  nominal: CivilDate,
): number | null {
  if (compareCivilDates(firstDate, nominal) >= 0) return portion.firstOrdinal;
  return firstOrdinalAtOrAfterYear(portion.layout, nominal.year, nominal.month, nominal.day);
}

function candidateInPortion(portion: YearPortion, nominal: CivilDate): ResolvedDay | null {
  const firstDate = dateOfOrdinal(portion.layout, portion.firstOrdinal);
  const lastDate = dateOfOrdinal(portion.layout, portion.lastOrdinal);
  if (firstDate === null || lastDate === null) return null;
  if (compareCivilDates(lastDate, nominal) < 0) return null;
  const ordinal = candidateOrdinal(portion, firstDate, nominal);
  if (ordinal === null || ordinal < portion.firstOrdinal || ordinal > portion.lastOrdinal)
    return null;
  return resolveDay(portion, ordinal);
}

function firstDayInYear(calendar: CalendarSet, nominal: CivilDate): ResolvedDay | null {
  for (let index = 0; index < calendar.versions.length; index++) {
    const portion = yearPortion(calendar, index, nominal.year);
    if (portion === null) continue;
    const candidate = candidateInPortion(portion, nominal);
    if (candidate !== null) return candidate;
  }
  return null;
}

function lastDayInYear(calendar: CalendarSet, year: number): ResolvedDay | null {
  for (let index = calendar.versions.length - 1; index >= 0; index--) {
    const portion = yearPortion(calendar, index, year);
    if (portion === null) continue;
    const resolved = resolveDay(portion, portion.lastOrdinal);
    if (resolved !== null) return resolved;
  }
  return null;
}

function resolveNominal(calendar: CalendarSet, nominal: CivilDate): ResolvedOccurrence | null {
  const onOrAfter = firstDayInYear(calendar, nominal);
  const resolved = onOrAfter ?? lastDayInYear(calendar, nominal.year);
  if (resolved === null) return null;
  return { ...resolved, suppressed: compareCivilDates(resolved.date, nominal) !== 0 };
}

function instantOfResolved(resolved: ResolvedDay): Instant | null {
  const day = resolved.startDay + (resolved.ordinal - resolved.anchorOrdinal);
  return Number.isSafeInteger(day) ? instantOfDay(day) : null;
}

/** One observed birthday: the nominal year and the day the civil rule chooses. */
export interface BirthdayOccurrence {
  readonly resident: ResidentId;
  readonly year: number;
  readonly date: CivilDate;
  readonly instant: Instant;
  /** True when the nominal month/day does not exist in that year. */
  readonly suppressed: boolean;
}

/**
 * Observes a resident's birthday in `year`. The nominal date is the birth
 * month/day in that year; under NEXT_VALID_DAY it moves to the first existing
 * day of the year on or after the nominal date, or to the last existing day of
 * the year when none remains. The birth year itself has no anniversary.
 */
export function birthdayInYear(
  calendar: CalendarSet,
  birth: Instant,
  resident: ResidentId,
  year: number,
): Result<BirthdayOccurrence | null, TimeError> {
  if (!Number.isSafeInteger(birth)) return err("INVALID_INSTANT");
  if (!Number.isSafeInteger(year)) return err("INVALID_DATE");
  const birthDate = dateOfInstant(calendar, birth);
  if (!birthDate.ok) return birthDate;
  if (year < birthDate.value.year) return err("BEFORE_BIRTH");
  if (year === birthDate.value.year) return ok(null);
  const resolved = resolveNominal(calendar, {
    year,
    month: birthDate.value.month,
    day: birthDate.value.day,
  });
  if (resolved === null) return ok(null);
  const instant = instantOfResolved(resolved);
  if (instant === null) return err("OUT_OF_RANGE");
  return ok({
    resident,
    year,
    date: resolved.date,
    instant,
    suppressed: resolved.suppressed,
  });
}

/**
 * Chronological age in civil years at an instant. The age turns on the first
 * second of the observed birthday, under the calendar in force for that year.
 */
export function ageInYears(
  calendar: CalendarSet,
  birth: Instant,
  at: Instant,
): Result<number, TimeError> {
  if (!Number.isSafeInteger(birth) || !Number.isSafeInteger(at)) return err("INVALID_INSTANT");
  if (at < birth) return err("BEFORE_BIRTH");
  const birthDate = dateOfInstant(calendar, birth);
  if (!birthDate.ok) return birthDate;
  const targetDate = dateOfInstant(calendar, at);
  if (!targetDate.ok) return targetDate;
  const years = targetDate.value.year - birthDate.value.year;
  if (years <= 0) return ok(0);
  const resolved = resolveNominal(calendar, {
    year: targetDate.value.year,
    month: birthDate.value.month,
    day: birthDate.value.day,
  });
  const instant = resolved === null ? null : instantOfResolved(resolved);
  if (instant === null) return err("OUT_OF_RANGE");
  return ok(at < instant ? years - 1 : years);
}

/** A deadline contract: creation fact, contracting instant and civil due date. */
export interface DeadlineInput {
  readonly id: VillageFactId;
  readonly contractedAt: Instant;
  readonly dueDate: CivilDate;
}

/** A deadline resolved once under the calendar table in force at contracting. */
export interface Deadline {
  readonly id: VillageFactId;
  readonly contractedAt: Instant;
  readonly ruleVersion: CalendarVersionId;
  readonly dueDate: CivilDate;
  /** Start of the due day in the captured table; a later reform does not move it. */
  readonly due: Instant;
}

/**
 * Resolves a contractual due date with the calendar version in force when the
 * contract was made. The returned record fixes the instant; later calendar
 * versions never rewrite it.
 */
export function contractDeadline(
  calendar: CalendarSet,
  input: DeadlineInput,
): Result<Deadline, TimeError> {
  if (!Number.isSafeInteger(input.contractedAt)) return err("INVALID_INSTANT");
  const resolved = dueUnder(calendar, input.contractedAt, input.dueDate);
  if (!resolved.ok) return resolved;
  if (resolved.value.due < input.contractedAt) return err("BEFORE_CONTRACT");
  return ok({
    id: input.id,
    contractedAt: input.contractedAt,
    ruleVersion: resolved.value.ruleVersion.id,
    dueDate: input.dueDate,
    due: resolved.value.due,
  });
}

function dueUnder(
  calendar: CalendarSet,
  contractedAt: Instant,
  dueDate: CivilDate,
): Result<{ readonly ruleVersion: CalendarVersion; readonly due: Instant }, TimeError> {
  if (!validDateShape(dueDate)) return err("INVALID_DATE");
  const ruleVersion = versionAtInstant(calendar, contractedAt);
  if (ruleVersion === null) return err("INVALID_CALENDAR");
  const layout = layoutOf(ruleVersion.months);
  const anchor = layout === null ? null : ordinalOf(layout, ruleVersion.anchor);
  if (layout === null || anchor === null) return err("INVALID_CALENDAR");
  if (!dateInLayout(layout, dueDate)) return err("NONEXISTENT_DATE");
  const ordinal = ordinalOf(layout, dueDate);
  if (ordinal === null) return err("OUT_OF_RANGE");
  const day = startDayOf(ruleVersion) + (ordinal - anchor);
  const due = Number.isSafeInteger(day) ? instantOfDay(day) : null;
  return due === null ? err("OUT_OF_RANGE") : ok({ ruleVersion, due });
}

/** A birthday occurrence key: one claim per resident and nominal year. */
export interface BirthdayClaim {
  readonly resident: ResidentId;
  readonly year: number;
}

/** Occurrences already processed; both lists stay sorted by their stable keys. */
export interface OccurrenceLedger {
  readonly birthdays: readonly BirthdayClaim[];
  readonly deadlines: readonly VillageFactId[];
}

/** An empty ledger, before any birthday or deadline is processed. */
export function emptyOccurrences(): OccurrenceLedger {
  return { birthdays: [], deadlines: [] };
}

function compareClaims(first: BirthdayClaim, second: BirthdayClaim): number {
  if (first.resident !== second.resident) return first.resident < second.resident ? -1 : 1;
  if (first.year !== second.year) return first.year < second.year ? -1 : 1;
  return 0;
}

/** Marks a birthday as processed; the second claim of the same year is refused. */
export function processBirthday(
  ledger: OccurrenceLedger,
  resident: ResidentId,
  year: number,
): { readonly ledger: OccurrenceLedger; readonly first: boolean } {
  const seen = ledger.birthdays.some((claim) => claim.resident === resident && claim.year === year);
  if (seen) return { ledger, first: false };
  const birthdays = [...ledger.birthdays, { resident, year }].sort(compareClaims);
  return { ledger: { ...ledger, birthdays }, first: true };
}

/** Marks a deadline as processed; the second claim of the same id is refused. */
export function processDeadline(
  ledger: OccurrenceLedger,
  deadline: VillageFactId,
): { readonly ledger: OccurrenceLedger; readonly first: boolean } {
  if (ledger.deadlines.includes(deadline)) return { ledger, first: false };
  const deadlines = [...ledger.deadlines, deadline].sort(compareIds);
  return { ledger: { ...ledger, deadlines }, first: true };
}
