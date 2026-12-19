/**
 * Reference calendars and small helpers for the village time tests (TEM-01).
 * Every value is synthetic: the reference year has 365 days, like village.md
 * §7.1, and the reform skips five days on the fourth birthday of a resident.
 */
import type { Result } from "../../src/domain/result.ts";
import {
  dateOfInstant,
  instantOfDate,
  toInstant,
  SECONDS_PER_DAY,
  type CalendarSet,
  type CivilDate,
  type Instant,
} from "../../src/village/calendar.ts";
import {
  allocateVillageFact,
  emptyVillageIdentity,
  registerHousehold,
  registerResident,
  type HouseholdId,
  type VillageFactId,
  type VillageIdentityRegistry,
} from "../../src/village/ids.ts";
import { parseCalendarSet } from "../../src/village/schema.ts";

/** The twelve months of the reference civil calendar: 365 days. */
export const REFERENCE_MONTHS: readonly number[] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/** Day number (from the epoch) of the reform and of the birth used in the tests. */
export const REFORM_DAY = 1163;
export const BIRTH_INSTANT = 68 * SECONDS_PER_DAY;
export const REFORM_INSTANT = REFORM_DAY * SECONDS_PER_DAY;

/** Unwraps a Result in test support; a failure is a broken fixture. */
export function value<T, E>(result: Result<T, E>): T {
  if (!result.ok) throw new Error(String(result.error));
  return result.value;
}

function calendarFrom(raw: unknown): CalendarSet {
  return value(parseCalendarSet(raw));
}

/** The unreformed reference calendar: epoch at year 1, month 1, day 1. */
export function referenceCalendar(): CalendarSet {
  return calendarFrom({
    epoch: { date: { year: 1, month: 1, day: 1 }, calendarVersion: 1 },
    versions: [
      {
        id: 1,
        validFrom: 0,
        anchor: { year: 1, month: 1, day: 1 },
        months: REFERENCE_MONTHS,
        suppressedBirthday: "NEXT_VALID_DAY",
      },
    ],
  });
}

/**
 * The same calendar after a reform effective on day 1163 (year 4, month 3,
 * day 10 in the old table). The new table starts at year 4, month 3, day 15:
 * days 10 to 14 never exist in the timeline.
 */
export function reformedCalendar(): CalendarSet {
  return calendarFrom({
    epoch: { date: { year: 1, month: 1, day: 1 }, calendarVersion: 1 },
    versions: [
      {
        id: 1,
        validFrom: 0,
        anchor: { year: 1, month: 1, day: 1 },
        months: REFERENCE_MONTHS,
        suppressedBirthday: "NEXT_VALID_DAY",
      },
      {
        id: 2,
        validFrom: REFORM_INSTANT,
        anchor: { year: 4, month: 3, day: 15 },
        months: REFERENCE_MONTHS,
        suppressedBirthday: "NEXT_VALID_DAY",
      },
    ],
  });
}

export function instant(seconds: number): Instant {
  return value(toInstant(seconds));
}

export function startOfDay(day: number): Instant {
  return instant(day * SECONDS_PER_DAY);
}

function sameDate(first: CivilDate, second: CivilDate): boolean {
  return first.year === second.year && first.month === second.month && first.day === second.day;
}

/** True when the first and last second of `day` map to one date that round-trips. */
export function roundTripsDay(calendar: CalendarSet, day: number): boolean {
  const start = startOfDay(day);
  const end = instant(day * SECONDS_PER_DAY + SECONDS_PER_DAY - 1);
  const first = dateOfInstant(calendar, start);
  const last = dateOfInstant(calendar, end);
  if (!first.ok || !last.ok) return false;
  const back = instantOfDate(calendar, first.value);
  return sameDate(first.value, last.value) && back.ok && back.value === start;
}

/** An empty identity registry with the reference campaign epoch. */
export function identityRegistry(): VillageIdentityRegistry {
  return emptyVillageIdentity(referenceCalendar().epoch);
}

export function allocateFact(registry: VillageIdentityRegistry): {
  readonly registry: VillageIdentityRegistry;
  readonly id: VillageFactId;
} {
  return value(allocateVillageFact(registry));
}

export function addHousehold(registry: VillageIdentityRegistry): {
  readonly registry: VillageIdentityRegistry;
  readonly id: HouseholdId;
} {
  const fact = allocateFact(registry);
  const registered = value(registerHousehold(fact.registry, { creationEvent: fact.id }));
  return { registry: registered.registry, id: registered.id };
}

export interface ResidentOptions {
  readonly bornAt?: Instant | null;
  readonly household?: HouseholdId | null;
  readonly ordinal?: number | null;
}

export function addResident(
  registry: VillageIdentityRegistry,
  options: ResidentOptions = {},
): {
  readonly registry: VillageIdentityRegistry;
  readonly id: number;
  readonly event: VillageFactId;
} {
  const fact = allocateFact(registry);
  const registered = value(
    registerResident(fact.registry, {
      creationEvent: fact.id,
      bornAt: options.bornAt ?? null,
      family: options.household ?? null,
      childOrdinal: options.ordinal ?? null,
    }),
  );
  return { registry: registered.registry, id: registered.id, event: fact.id };
}
