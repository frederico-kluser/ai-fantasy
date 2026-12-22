/** Shared projections of TEM-01 for a confirmed day and a single requested batch. */
import {
  dateOfInstant,
  HORIZON_SECONDS,
  instantOfDate,
  SECONDS_PER_DAY,
  type CalendarSet,
  type Instant,
} from "@ai-fantasy/engine";
import type { VillageClock } from "./protocol.ts";

const MAX_BATCH = 90 * SECONDS_PER_DAY;

function parseDay(calendar: CalendarSet, text: string): number | null {
  if (!/^\d{1,2}\/\d{1,2}\/\d{1,4}$/.test(text)) return null;
  const [day = 0, month = 0, year = 0] = text.split("/").map(Number);
  const result = instantOfDate(calendar, { year, month, day });
  return result.ok ? result.value : null;
}

/** Resume reuses the original denominator. A new order starts at the confirmed instant. */
export function nextCut(
  calendar: CalendarSet,
  clock: VillageClock,
  date: string | null,
): VillageClock | null {
  const target = date === null ? clock.target : parseDay(calendar, date);
  if (target === null || target <= clock.at || target > HORIZON_SECONDS) return null;
  const from = date === null ? clock.from : clock.at;
  return { from, at: Math.min(target, clock.at + MAX_BATCH), target };
}

/** Invalid instants have no valid presentation, so they fail the reply schema. */
export function dayLabel(calendar: CalendarSet, at: number): string {
  const result = dateOfInstant(calendar, at as Instant);
  if (!result.ok) return "";
  const { day, month, year } = result.value;
  return [
    String(day).padStart(2, "0"),
    String(month).padStart(2, "0"),
    String(year).padStart(4, "0"),
  ].join("/");
}
