/**
 * Semantic validation of a village calendar set (village.md §3.4, ADR 0034).
 * Structural validation belongs to the schema; here the epoch, the day-aligned
 * validity windows and the strictly increasing civil dates of each reform are
 * checked so a conversion never silently repeats or rewrites a date.
 */
import { itemAt } from "../domain/lookup.ts";
import { div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import {
  compareCivilDates,
  dateOfOrdinal,
  dateInLayout,
  layoutOf,
  ordinalOf,
  startDayOf,
  SUPPRESSED_BIRTHDAY_RULES,
  SECONDS_PER_DAY,
  type CalendarSet,
  type CalendarVersion,
  type CivilDate,
  type TimeError,
} from "./calendar.ts";

function isDayAligned(instant: number): boolean {
  return (
    Number.isSafeInteger(instant) && div(instant, SECONDS_PER_DAY) * SECONDS_PER_DAY === instant
  );
}

function epochMatches(calendar: CalendarSet): boolean {
  const first = calendar.versions[0];
  if (first === undefined) return false;
  return (
    first.id === calendar.epoch.calendarVersion &&
    first.validFrom === 0 &&
    compareCivilDates(first.anchor, calendar.epoch.date) === 0
  );
}

function versionIsValid(version: CalendarVersion): boolean {
  if (!Number.isSafeInteger(version.id) || version.id < 0) return false;
  if (!isDayAligned(version.validFrom)) return false;
  if (!SUPPRESSED_BIRTHDAY_RULES.includes(version.suppressedBirthday)) return false;
  const layout = layoutOf(version.months);
  return (
    layout !== null &&
    dateInLayout(layout, version.anchor) &&
    ordinalOf(layout, version.anchor) !== null
  );
}

function previousLastDate(previous: CalendarVersion, currentStartDay: number): CivilDate | null {
  const layout = layoutOf(previous.months);
  const anchor = layout === null ? null : ordinalOf(layout, previous.anchor);
  if (layout === null || anchor === null) return null;
  const lastDay = currentStartDay - 1;
  const lastOrdinal = anchor + (lastDay - startDayOf(previous));
  if (!Number.isSafeInteger(lastOrdinal)) return null;
  return dateOfOrdinal(layout, lastOrdinal);
}

function versionFollows(calendar: CalendarSet, index: number): boolean {
  if (index === 0) return true;
  const previous = itemAt(calendar.versions, index - 1);
  const version = itemAt(calendar.versions, index);
  if (version.validFrom <= previous.validFrom) return false;
  const lastDate = previousLastDate(previous, startDayOf(version));
  return lastDate !== null && compareCivilDates(lastDate, version.anchor) < 0;
}

/**
 * Checks the calendar set's epoch, versions, unique ids and strictly increasing
 * civil dates; returns the same set when valid.
 */
export function checkCalendarSet(calendar: CalendarSet): Result<CalendarSet, TimeError> {
  if (!epochMatches(calendar)) return err("INVALID_CALENDAR");
  const ids = new Set<number>();
  for (const [index, version] of calendar.versions.entries()) {
    if (!versionIsValid(version) || ids.has(version.id)) return err("INVALID_CALENDAR");
    ids.add(version.id);
    if (!versionFollows(calendar, index)) return err("INVALID_CALENDAR");
  }
  return ok(calendar);
}
