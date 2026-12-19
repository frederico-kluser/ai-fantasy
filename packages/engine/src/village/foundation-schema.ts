/**
 * Versioned shapes of the canonical village foundation (ADR 0040, LAR-01).
 * External data passes the strict schema and then the semantic checks of
 * `checkVillageFoundation`; an unknown version or malformed shape is a typed
 * failure, never a partially accepted document.
 */
import { z } from "zod";

import { err, type Result } from "../domain/result.ts";
import { checkVillageFoundation } from "./foundation-check.ts";
import { foundationFailure } from "./foundation-shared.ts";
import {
  FOUNDATION_FORMAT_VERSION,
  PLACE_KINDS,
  PLACE_OFFER_KINDS,
  PLACE_PRIVACIES,
  type FoundationError,
  type VillageFoundation,
} from "./foundation-types.ts";
import type { HouseholdId, ResidentId, VillagePlaceId } from "./ids.ts";
import { calendarSetSchema, instantSchema, villageIdentityRegistrySchema } from "./schema.ts";

function brandedId<T extends number>() {
  return z
    .int()
    .min(0)
    .transform((value) => (value + 0) as T);
}

const residentIdSchema = brandedId<ResidentId>();
const householdIdSchema = brandedId<HouseholdId>();
const placeIdSchema = brandedId<VillagePlaceId>();

const householdSchema = z.strictObject({
  id: householdIdSchema,
  home: placeIdSchema,
});

const kinshipSchema = z.strictObject({
  kind: z.literal("PARENT"),
  parent: residentIdSchema,
  child: residentIdSchema,
});

const residenceSchema = z.strictObject({
  resident: residentIdSchema,
  household: householdIdSchema,
});

const ownershipSchema = z.strictObject({
  resident: residentIdSchema,
  place: placeIdSchema,
});

const offerSchema = z.strictObject({
  kind: z.enum(PLACE_OFFER_KINDS),
  knownBy: z.array(residentIdSchema),
});

const occupancySchema = z.strictObject({
  resident: residentIdSchema,
  from: instantSchema,
  until: instantSchema,
});

const placeSchema = z.strictObject({
  id: placeIdSchema,
  kind: z.enum(PLACE_KINDS),
  privacy: z.enum(PLACE_PRIVACIES),
  capacity: z.int().min(1),
  allowed: z.array(residentIdSchema),
  offers: z.array(offerSchema),
  occupancy: z.array(occupancySchema),
});

/** Strict shape of the canonical foundation document; semantics are checked separately. */
export const villageFoundationSchema = z.strictObject({
  formatVersion: z.literal(FOUNDATION_FORMAT_VERSION),
  calendar: calendarSetSchema,
  identities: villageIdentityRegistrySchema,
  households: z.array(householdSchema),
  places: z.array(placeSchema),
  kinship: z.array(kinshipSchema),
  residences: z.array(residenceSchema),
  ownerships: z.array(ownershipSchema),
});

const versionProbeSchema = z.object({ formatVersion: z.number() });

/**
 * Parses a serialized foundation: an unknown format version is
 * `UNSUPPORTED_FOUNDATION_VERSION`, a shape or schema failure is
 * `INVALID_FOUNDATION`, and a semantically broken document returns the first
 * typed failure naming its bond.
 */
export function parseVillageFoundation(raw: unknown): Result<VillageFoundation, FoundationError> {
  const probe = versionProbeSchema.safeParse(raw);
  if (probe.success && probe.data.formatVersion !== FOUNDATION_FORMAT_VERSION) {
    return err(foundationFailure("UNSUPPORTED_FOUNDATION_VERSION"));
  }
  const parsed = villageFoundationSchema.safeParse(raw);
  if (!parsed.success) return err(foundationFailure("INVALID_FOUNDATION"));
  return checkVillageFoundation(parsed.data);
}
