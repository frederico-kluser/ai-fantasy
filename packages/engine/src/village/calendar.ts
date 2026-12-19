/**
 * Civil time of a village campaign (village.md §3.4, ADR 0034, TEM-01): an
 * immutable epoch, integer seconds since it and versioned civil calendars. A
 * calendar version gives every year the sum of its months; ordinals count days
 * from year 1, month 1, day 1 of that version's own table, so every conversion
 * is exact integer arithmetic. A reform adds a table with its own validity and
 * never rewrites a recorded fact: converting an instant uses the table in force
 * there, and converting a date uses the table(s) that can contain it.
 */
import { itemAt } from "../domain/lookup.ts";
import { div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";

/** A campaign instant: safe integer seconds elapsed since the campaign epoch. */
export type Instant = number & { readonly __brand: "Instant" };

/** Id of a calendar table; unique within a calendar set. */
export type CalendarVersionId = number & { readonly __brand: "CalendarVersionId" };

/** Seconds in one civil day; the campaign clock has no leap seconds. */
export const SECONDS_PER_DAY = 86_400;

/** Horizon of the first delivery: 50 years of 365 days (village.md §7.1). */
export const HORIZON_YEARS = 50;
export const HORIZON_DAYS = 18_250;
export const HORIZON_SECONDS = 1_576_800_000;

/** Every expected failure of the time contract, as a value (development-rules §4). */
export type TimeError =
  | "INVALID_INSTANT"
  | "INVALID_DATE"
  | "NONEXISTENT_DATE"
  | "OUT_OF_CALENDAR_RANGE"
  | "AMBIGUOUS_DATE"
  | "UNKNOWN_CALENDAR_VERSION"
  | "INVALID_CALENDAR"
  | "BEFORE_BIRTH"
  | "BEFORE_CONTRACT"
  | "OUT_OF_RANGE";

/** A civil date in the table of one calendar version. */
export interface CivilDate {
  readonly year: number;
  readonly month: number;
  readonly day: number;
}

/** Declared rules for a birthday whose nominal date does not exist in its year. */
export const SUPPRESSED_BIRTHDAY_RULES = ["NEXT_VALID_DAY"] as const;

/** A rule for birthdays suppressed by an invalid or skipped date. */
export type SuppressedBirthdayRule = (typeof SUPPRESSED_BIRTHDAY_RULES)[number];

/** One version of the civil calendar, valid from a day boundary. */
export interface CalendarVersion {
  readonly id: CalendarVersionId;
  /** First instant of this table; must be a day boundary (a multiple of 86400). */
  readonly validFrom: Instant;
  /** Civil date of the day that starts at `validFrom`. */
  readonly anchor: CivilDate;
  /** Length in days of each month, in order; every year repeats this layout. */
  readonly months: readonly number[];
  /** Declared treatment of a birthday whose nominal month/day is absent that year. */
  readonly suppressedBirthday: SuppressedBirthdayRule;
}

/** Immutable campaign origin: instant 0 begins the day `date` of `calendarVersion`. */
export interface CampaignEpoch {
  readonly date: CivilDate;
  readonly calendarVersion: CalendarVersionId;
}

/** The campaign's versioned civil calendar. */
export interface CalendarSet {
  readonly epoch: CampaignEpoch;
  readonly versions: readonly CalendarVersion[];
}

/** A date a caller may pass to the date lookup. */
export interface DateLookup {
  /** The calendar version that must resolve the date; omitted means any version. */
  readonly version?: CalendarVersionId;
}

/** Month lengths and the starting ordinal of each month of one version. */
export interface MonthLayout {
  readonly yearDays: number;
  readonly starts: readonly number[];
}

/** Truncating div() adjusted for negative values: floor(a / b), with b > 0. */
export function floorDiv(a: number, b: number): number {
  const quotient = div(a, b);
  return a - quotient * b < 0 ? quotient - 1 : quotient;
}

/** A branded instant from a safe integer; any other value is INVALID_INSTANT. */
export function toInstant(value: number): Result<Instant, TimeError> {
  return Number.isSafeInteger(value) ? ok((value + 0) as Instant) : err("INVALID_INSTANT");
}

/** Whether `date` has safe integer fields and a positive month and day. */
export function validDateShape(date: CivilDate): boolean {
  return (
    Number.isSafeInteger(date.year) &&
    Number.isInteger(date.month) &&
    Number.isInteger(date.day) &&
    date.month >= 1 &&
    date.day >= 1
  );
}

/** The month offsets of a table; null when the month list cannot form a year. */
export function layoutOf(months: readonly number[]): MonthLayout | null {
  if (months.length === 0) return null;
  const starts = [0];
  let total = 0;
  for (const length of months) {
    if (!Number.isSafeInteger(length) || length < 1) return null;
    total += length;
    if (!Number.isSafeInteger(total)) return null;
    starts.push(total);
  }
  return { yearDays: total, starts };
}

/** Orders two civil dates by year, month and day. */
export function compareCivilDates(first: CivilDate, second: CivilDate): number {
  if (first.year !== second.year) return first.year < second.year ? -1 : 1;
  if (first.month !== second.month) return first.month < second.month ? -1 : 1;
  if (first.day !== second.day) return first.day < second.day ? -1 : 1;
  return 0;
}

/** Whether month and day exist in the layout of a year (the year is not checked). */
export function dateInLayout(layout: MonthLayout, date: CivilDate): boolean {
  const months = layout.starts.length - 1;
  if (date.month < 1 || date.month > months || date.day < 1) return false;
  const start = itemAt(layout.starts, date.month - 1);
  return date.day <= itemAt(layout.starts, date.month) - start;
}

/**
 * The elapsed days of a valid date from year 1, month 1, day 1 of its table.
 *
 * @returns the ordinal, or null if the date is invalid there or overflows.
 */
export function ordinalOf(layout: MonthLayout, date: CivilDate): number | null {
  if (!validDateShape(date) || !dateInLayout(layout, date)) return null;
  const yearStart = (date.year - 1) * layout.yearDays;
  if (!Number.isSafeInteger(yearStart)) return null;
  const ordinal = yearStart + itemAt(layout.starts, date.month - 1) + date.day - 1;
  return Number.isSafeInteger(ordinal) ? ordinal : null;
}

/** The civil date of an ordinal in the layout, or null when it overflows. */
export function dateOfOrdinal(layout: MonthLayout, ordinal: number): CivilDate | null {
  if (!Number.isSafeInteger(ordinal)) return null;
  const yearIndex = floorDiv(ordinal, layout.yearDays);
  const yearStart = yearIndex * layout.yearDays;
  const year = yearIndex + 1;
  if (!Number.isSafeInteger(year) || !Number.isSafeInteger(yearStart)) return null;
  const dayOfYear = ordinal - yearStart;
  if (dayOfYear < 0 || dayOfYear >= layout.yearDays) return null;
  let monthIndex = layout.starts.length - 2;
  while (monthIndex > 0 && dayOfYear < itemAt(layout.starts, monthIndex)) monthIndex--;
  const day = dayOfYear - itemAt(layout.starts, monthIndex) + 1;
  return { year, month: monthIndex + 1, day };
}

/**
 * The first ordinal of the year's layout whose date is not before
 * `year/month/day`. A month beyond the table or a day beyond the month moves to
 * the next month or next year, as the first date on or after the nominal one.
 */
export function firstOrdinalAtOrAfterYear(
  layout: MonthLayout,
  year: number,
  month: number,
  day: number,
): number | null {
  if (!Number.isSafeInteger(year) || !Number.isInteger(month) || !Number.isInteger(day)) {
    return null;
  }
  if (month < 1 || day < 1) return null;
  const yearStart = (year - 1) * layout.yearDays;
  if (!Number.isSafeInteger(yearStart)) return null;
  const months = layout.starts.length - 1;
  const inYear = month > months ? layout.yearDays : monthStartAtOrAfter(layout, month, day);
  const ordinal = yearStart + inYear;
  return Number.isSafeInteger(ordinal) ? ordinal : null;
}

function monthStartAtOrAfter(layout: MonthLayout, month: number, day: number): number {
  const start = itemAt(layout.starts, month - 1);
  const length = itemAt(layout.starts, month) - start;
  return start + Math.min(day - 1, length);
}

/** The absolute day number (from the epoch) on which a version starts. */
export function startDayOf(version: CalendarVersion): number {
  return div(version.validFrom, SECONDS_PER_DAY);
}

/** The start instant of an absolute day number, or null when it overflows. */
export function instantOfDay(day: number): Instant | null {
  if (!Number.isSafeInteger(day)) return null;
  const seconds = day * SECONDS_PER_DAY;
  return Number.isSafeInteger(seconds) ? ((seconds + 0) as Instant) : null;
}

/** The version in force at an instant: the last one whose `validFrom` has passed. */
export function versionAtInstant(calendar: CalendarSet, instant: Instant): CalendarVersion | null {
  const day = floorDiv(instant, SECONDS_PER_DAY);
  let chosen: CalendarVersion | null = null;
  for (const version of calendar.versions) {
    if (startDayOf(version) <= day) chosen = version;
    else break;
  }
  return chosen ?? calendar.versions[0] ?? null;
}

/**
 * The civil date of an instant under the version in force there.
 *
 * @returns the date, or INVALID_INSTANT, INVALID_CALENDAR or OUT_OF_RANGE.
 */
export function dateOfInstant(
  calendar: CalendarSet,
  instant: Instant,
): Result<CivilDate, TimeError> {
  if (!Number.isSafeInteger(instant)) return err("INVALID_INSTANT");
  const day = floorDiv(instant, SECONDS_PER_DAY);
  const version = versionAtInstant(calendar, instant);
  if (version === null) return err("INVALID_CALENDAR");
  const layout = layoutOf(version.months);
  if (layout === null) return err("INVALID_CALENDAR");
  const anchor = ordinalOf(layout, version.anchor);
  if (anchor === null) return err("INVALID_CALENDAR");
  const delta = day - startDayOf(version);
  if (!Number.isSafeInteger(delta)) return err("OUT_OF_RANGE");
  return dateAtOrdinal(layout, anchor + delta);
}

function dateAtOrdinal(layout: MonthLayout, ordinal: number): Result<CivilDate, TimeError> {
  if (!Number.isSafeInteger(ordinal)) return err("OUT_OF_RANGE");
  const date = dateOfOrdinal(layout, ordinal);
  return date === null ? err("OUT_OF_RANGE") : ok(date);
}

function dateInVersion(
  calendar: CalendarSet,
  version: CalendarVersion,
  date: CivilDate,
): Result<Instant, TimeError> {
  const layout = layoutOf(version.months);
  if (layout === null) return err("INVALID_CALENDAR");
  if (!dateInLayout(layout, date)) return err("NONEXISTENT_DATE");
  const ordinal = ordinalOf(layout, date);
  const anchor = ordinalOf(layout, version.anchor);
  if (ordinal === null) return err("OUT_OF_RANGE");
  if (anchor === null) return err("INVALID_CALENDAR");
  const day = startDayOf(version) + (ordinal - anchor);
  if (!Number.isSafeInteger(day)) return err("OUT_OF_RANGE");
  if (!coveredByVersion(calendar, version, day)) return err("OUT_OF_CALENDAR_RANGE");
  const instant = instantOfDay(day);
  return instant === null ? err("OUT_OF_RANGE") : ok(instant);
}

function coveredByVersion(calendar: CalendarSet, version: CalendarVersion, day: number): boolean {
  const index = calendar.versions.indexOf(version);
  if (index > 0 && day < startDayOf(version)) return false;
  const next = calendar.versions[index + 1];
  return next === undefined || day < startDayOf(next);
}

/**
 * The instant at which a civil date starts. Without `lookup.version`, every
 * version that can contain the date is searched; two matches are AMBIGUOUS_DATE.
 * The first version also resolves dates before the epoch (founders' births).
 *
 * @returns the instant, or a typed time error.
 */
export function instantOfDate(
  calendar: CalendarSet,
  date: CivilDate,
  lookup: DateLookup = {},
): Result<Instant, TimeError> {
  if (!validDateShape(date)) return err("INVALID_DATE");
  if (lookup.version !== undefined) return instantInNamedVersion(calendar, date, lookup.version);
  const matches = matchingInstants(calendar, date);
  if (!matches.ok) return matches;
  if (matches.value.length > 1) return err("AMBIGUOUS_DATE");
  const only = matches.value[0];
  return only === undefined ? err("NONEXISTENT_DATE") : ok(only);
}

function instantInNamedVersion(
  calendar: CalendarSet,
  date: CivilDate,
  versionId: CalendarVersionId,
): Result<Instant, TimeError> {
  const version = calendar.versions.find(({ id }) => id === versionId);
  return version === undefined
    ? err("UNKNOWN_CALENDAR_VERSION")
    : dateInVersion(calendar, version, date);
}

function matchingInstants(
  calendar: CalendarSet,
  date: CivilDate,
): Result<readonly Instant[], TimeError> {
  const matches: Instant[] = [];
  for (const version of calendar.versions) {
    const found = dateInVersion(calendar, version, date);
    if (found.ok) matches.push(found.value);
    else if (found.error === "INVALID_CALENDAR" || found.error === "OUT_OF_RANGE") {
      return err(found.error);
    }
  }
  return ok(matches);
}
