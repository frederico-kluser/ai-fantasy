/**
 * Versioned shapes of the housing-rights opening and closed state (ADR 0048,
 * LAR-05). External data passes the strict schema and then the semantic checks
 * of the housing state; an unknown version or malformed shape is a typed
 * failure, never a partially accepted document.
 */
import { z } from "zod";

import { err, ok, type Result } from "../domain/result.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import { checkHousingOpeningShape, checkVillageHousing } from "./housing-check.ts";
import { housingFailure } from "./housing-shared.ts";
import {
  HOUSING_FORMAT_VERSION,
  HOUSING_RIGHT_KINDS,
  HOUSING_RIGHT_SCOPES,
  HOUSING_TRANSFER_AUTHORIZATIONS,
  HOUSING_TRANSITION_KINDS,
  HOUSING_END_CAUSES,
  type HousingError,
  type HousingRightId,
  type VillageHousing,
  type VillageHousingOpening,
} from "./housing-types.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";
import { instantSchema } from "./schema.ts";

function brandedId<T extends number>() {
  return z
    .int()
    .min(0)
    .transform((value) => (value + 0) as T);
}

const rightIdSchema = brandedId<HousingRightId>();
const residentIdSchema = brandedId<ResidentId>();
const placeIdSchema = brandedId<VillagePlaceId>();
const factIdSchema = brandedId<VillageFactId>();
const endCauseSchema = z.enum(HOUSING_END_CAUSES);

const costSchema = z.strictObject({
  place: placeIdSchema,
  amount: z.int().min(0),
});

const rightEndSchema = z.strictObject({
  cause: endCauseSchema,
  at: instantSchema,
  fact: factIdSchema,
});

const rightSchema = z.strictObject({
  id: rightIdSchema,
  kind: z.enum(HOUSING_RIGHT_KINDS),
  holder: residentIdSchema,
  place: placeIdSchema,
  scope: z.enum(HOUSING_RIGHT_SCOPES),
  from: instantSchema,
  until: instantSchema.nullable(),
  transfer: z.enum(HOUSING_TRANSFER_AUTHORIZATIONS),
  endCauses: z.array(endCauseSchema),
  end: rightEndSchema.nullable(),
});

const transitionSchema = z.strictObject({
  actor: residentIdSchema,
  fact: factIdSchema,
  kind: z.enum(HOUSING_TRANSITION_KINDS),
  place: placeIdSchema,
  effectiveAt: instantSchema,
  created: z.array(rightIdSchema),
  ended: z.array(rightIdSchema),
  residents: z.array(residentIdSchema),
  cause: endCauseSchema.nullable(),
});

const noticeSubjectSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("TRANSITION"), fact: factIdSchema }),
  z.strictObject({ kind: z.literal("RIGHT"), right: rightIdSchema }),
]);

const noticeSchema = z.strictObject({
  fact: factIdSchema,
  resident: residentIdSchema,
  subject: noticeSubjectSchema,
  learnedAt: instantSchema,
});

/** Shape of the housing opening document; order and semantics are checked separately. */
export const villageHousingOpeningSchema = z.strictObject({
  formatVersion: z.literal(HOUSING_FORMAT_VERSION),
  costs: z.array(costSchema),
});

/** Shape of the closed housing state; semantics and closure are checked separately. */
export const villageHousingSchema = z.strictObject({
  formatVersion: z.literal(HOUSING_FORMAT_VERSION),
  costs: z.array(costSchema),
  rights: z.array(rightSchema),
  transitions: z.array(transitionSchema),
  notices: z.array(noticeSchema),
  nextRight: z.int().min(0),
});

const versionProbeSchema = z.object({ formatVersion: z.number() });

/**
 * Parses a housing opening: an unknown version is UNSUPPORTED_HOUSING_VERSION,
 * a shape or canonical-order failure is INVALID_HOUSING_OPENING.
 */
export function parseVillageHousingOpening(
  raw: unknown,
): Result<VillageHousingOpening, HousingError> {
  const probe = versionProbeSchema.safeParse(raw);
  if (probe.success && probe.data.formatVersion !== HOUSING_FORMAT_VERSION) {
    return err(housingFailure("UNSUPPORTED_HOUSING_VERSION"));
  }
  const parsed = villageHousingOpeningSchema.safeParse(raw);
  if (!parsed.success) return err(housingFailure("INVALID_HOUSING_OPENING"));
  const failure = checkHousingOpeningShape(parsed.data);
  return failure === null ? ok(parsed.data) : err(failure);
}

/**
 * Parses a serialized housing state against the foundation: an unknown version
 * is UNSUPPORTED_HOUSING_VERSION, a shape failure is INVALID_HOUSING, and the
 * semantic checks return the first broken invariant without accepting the doc.
 */
export function parseVillageHousing(
  raw: unknown,
  foundation: VillageFoundation,
): Result<VillageHousing, HousingError> {
  const probe = versionProbeSchema.safeParse(raw);
  if (probe.success && probe.data.formatVersion !== HOUSING_FORMAT_VERSION) {
    return err(housingFailure("UNSUPPORTED_HOUSING_VERSION"));
  }
  const parsed = villageHousingSchema.safeParse(raw);
  if (!parsed.success) return err(housingFailure("INVALID_HOUSING"));
  return checkVillageHousing(foundation, parsed.data);
}
