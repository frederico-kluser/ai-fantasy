/**
 * Versioned shape of the canonical visits state (ADR 0042, LAR-02). External
 * data passes the strict schema and then the semantic checks against the
 * foundation; an unknown version or malformed shape is a typed failure, never
 * a partially accepted document.
 */
import { z } from "zod";

import { err, type Result } from "../domain/result.ts";
import { visitsFailure } from "./visits-common.ts";
import { checkVillageVisits } from "./visits-check.ts";
import {
  VISITS_FORMAT_VERSION,
  VISIT_ACTIVITIES,
  type VillageVisits,
  type VisitsError,
} from "./visits-types.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";
import { instantSchema } from "./schema.ts";

function brandedId<T extends number>() {
  return z
    .int()
    .min(0)
    .transform((value) => (value + 0) as T);
}

const residentIdSchema = brandedId<ResidentId>();
const placeIdSchema = brandedId<VillagePlaceId>();
const eventIdSchema = brandedId<VillageFactId>();

const staySchema = z.strictObject({
  eventId: eventIdSchema,
  resident: residentIdSchema,
  place: placeIdSchema,
  activity: z.enum(VISIT_ACTIVITIES),
  from: instantSchema,
  until: instantSchema,
});

const moveSchema = z.strictObject({
  eventId: eventIdSchema,
  resident: residentIdSchema,
  fromPlace: placeIdSchema,
  toPlace: placeIdSchema,
  departAt: instantSchema,
  unavailableSeconds: z.int().min(0),
  arriveAt: instantSchema,
});

const meetingSchema = z.strictObject({
  eventId: eventIdSchema,
  place: placeIdSchema,
  from: instantSchema,
  until: instantSchema,
  attention: z.array(residentIdSchema),
});

/** Strict shape of the canonical visits state; semantics are checked separately. */
export const villageVisitsSchema = z.strictObject({
  formatVersion: z.literal(VISITS_FORMAT_VERSION),
  stays: z.array(staySchema),
  moves: z.array(moveSchema),
  meetings: z.array(meetingSchema),
});

const versionProbeSchema = z.object({ formatVersion: z.number() });

/**
 * Parses a serialized visits state against the foundation: unknown version is
 * `UNSUPPORTED_VISITS_VERSION`, a shape failure is `INVALID_VISITS`, and a
 * semantic failure returns the first typed diagnosis.
 */
export function parseVillageVisits(
  raw: unknown,
  foundation: VillageFoundation,
): Result<VillageVisits, VisitsError> {
  const probe = versionProbeSchema.safeParse(raw);
  if (probe.success && probe.data.formatVersion !== VISITS_FORMAT_VERSION) {
    return err(visitsFailure("UNSUPPORTED_VISITS_VERSION"));
  }
  const parsed = villageVisitsSchema.safeParse(raw);
  if (!parsed.success) return err(visitsFailure("INVALID_VISITS"));
  return checkVillageVisits(foundation, parsed.data);
}
