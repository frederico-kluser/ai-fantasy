/**
 * Schemas of the persisted village time and identity documents (village.md
 * §3.2 and §3.4, TEM-01). Data from disk or another process is validated by
 * shape and then by the semantic checks of the calendar and identity modules;
 * each failure is a typed error value, never a partially read document.
 */
import { z } from "zod";

import { err, type Result } from "../domain/result.ts";
import {
  SUPPRESSED_BIRTHDAY_RULES,
  type CalendarSet,
  type CalendarVersionId,
  type Instant,
  type TimeError,
} from "./calendar.ts";
import { checkCalendarSet } from "./calendar-check.ts";
import {
  checkIdentityRegistry,
  type HouseholdId,
  type IdentityError,
  type ResidentId,
  type VillageFactId,
  type VillageIdentityRegistry,
  type VillagePlaceId,
} from "./ids.ts";

function brandedId<T extends number>() {
  return z
    .int()
    .min(0)
    .transform((value) => (value + 0) as T);
}

/** A safe integer instant from serialized data. */
export const instantSchema = z.int().transform((value) => (value + 0) as Instant);

/** A civil date from serialized data: safe year, positive integer month and day. */
export const civilDateSchema = z.strictObject({
  year: z.int(),
  month: z.int().min(1),
  day: z.int().min(1),
});

const calendarVersionSchema = z.strictObject({
  id: brandedId<CalendarVersionId>(),
  validFrom: instantSchema,
  anchor: civilDateSchema,
  months: z.array(z.int().min(1)).min(1).max(24),
  suppressedBirthday: z.enum(SUPPRESSED_BIRTHDAY_RULES),
});

/** The immutable campaign epoch of a calendar set. */
export const campaignEpochSchema = z.strictObject({
  date: civilDateSchema,
  calendarVersion: brandedId<CalendarVersionId>(),
});

/** A complete calendar set as saved; semantic checks reject overlapping reforms. */
export const calendarSetSchema = z
  .strictObject({
    epoch: campaignEpochSchema,
    versions: z.array(calendarVersionSchema).min(1),
  })
  .superRefine((calendar, context) => {
    const checked = checkCalendarSet(calendar);
    if (!checked.ok) context.addIssue({ code: "custom", message: checked.error });
  });

const residentIdentitySchema = z.strictObject({
  id: brandedId<ResidentId>(),
  createdBy: brandedId<VillageFactId>(),
  bornAt: instantSchema.nullable(),
  family: brandedId<HouseholdId>().nullable(),
  childOrdinal: z.int().min(1).nullable(),
});

const householdIdentitySchema = z.strictObject({
  id: brandedId<HouseholdId>(),
  createdBy: brandedId<VillageFactId>(),
});

const placeIdentitySchema = z.strictObject({
  id: brandedId<VillagePlaceId>(),
  createdBy: brandedId<VillageFactId>(),
});

/** The identity registry as saved, with its epoch and never-recycled counters. */
export const villageIdentityRegistrySchema = z
  .strictObject({
    epoch: campaignEpochSchema,
    nextResident: z.int().min(0),
    nextHousehold: z.int().min(0),
    nextPlace: z.int().min(0),
    nextFact: z.int().min(0),
    residents: z.array(residentIdentitySchema),
    households: z.array(householdIdentitySchema),
    places: z.array(placeIdentitySchema),
  })
  .superRefine((registry, context) => {
    const checked = checkIdentityRegistry(registry);
    if (!checked.ok) context.addIssue({ code: "custom", message: checked.error });
  });

/** Parses a serialized calendar set; any shape or semantic failure is INVALID_CALENDAR. */
export function parseCalendarSet(raw: unknown): Result<CalendarSet, TimeError> {
  const parsed = calendarSetSchema.safeParse(raw);
  return parsed.success ? checkCalendarSet(parsed.data) : err("INVALID_CALENDAR");
}

/** Parses a serialized identity registry; any failure is INVALID_IDENTITY_REGISTRY. */
export function parseIdentityRegistry(
  raw: unknown,
): Result<VillageIdentityRegistry, IdentityError> {
  const parsed = villageIdentityRegistrySchema.safeParse(raw);
  return parsed.success ? checkIdentityRegistry(parsed.data) : err("INVALID_IDENTITY_REGISTRY");
}
