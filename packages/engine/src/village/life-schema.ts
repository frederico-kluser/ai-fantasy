/**
 * Versioned shape of the canonical village life state (ADR 0044, VID-01).
 * External data passes the strict schema and then the semantic checks against
 * the embedded TEM-01 calendar; an unknown version or malformed shape is a
 * typed failure, never a partially accepted document.
 */
import { z } from "zod";

import { toBp } from "../domain/bp.ts";
import { err, type Result } from "../domain/result.ts";
import {
  LIFE_DATE_CERTAINTIES,
  BIRTH_IMPUTATION_METHODS,
  CARE_DEPENDENCIES,
  LIFE_FORMAT_VERSION,
  LIFE_PROFILE_VERSION,
  LIFE_STAGES,
  type LifeError,
  type VillageLifeState,
} from "./life-types.ts";
import { checkVillageLifeState } from "./life-check.ts";
import type { ResidentId } from "./ids.ts";
import { calendarSetSchema, instantSchema } from "./schema.ts";

function brandedResident() {
  return z
    .int()
    .min(0)
    .transform((value) => (value + 0) as ResidentId);
}

const capabilitySchema = z.strictObject({
  selfCare: z
    .int()
    .min(0)
    .max(10_000)
    .transform((value) => toBp(value)),
  mobility: z
    .int()
    .min(0)
    .max(10_000)
    .transform((value) => toBp(value)),
  work: z
    .int()
    .min(0)
    .max(10_000)
    .transform((value) => toBp(value)),
  cognition: z
    .int()
    .min(0)
    .max(10_000)
    .transform((value) => toBp(value)),
});

const positionSchema = z.strictObject({
  step: z.int().min(0),
  stage: z.enum(LIFE_STAGES),
  care: z.enum(CARE_DEPENDENCIES),
  capabilities: capabilitySchema,
});

const birthIntervalSchema = z.strictObject({
  earliest: instantSchema,
  latest: instantSchema,
});

const imputationSchema = z.strictObject({
  method: z.enum(BIRTH_IMPUTATION_METHODS),
  at: instantSchema,
});

const birthSchema = z.discriminatedUnion("certainty", [
  z.strictObject({
    certainty: z.literal("EXACT"),
    instant: instantSchema,
  }),
  z.strictObject({
    certainty: z.literal("APPROXIMATE"),
    interval: birthIntervalSchema,
    imputation: imputationSchema,
  }),
  z.strictObject({ certainty: z.literal("UNKNOWN") }),
]);

const transitionSchema = z.strictObject({
  step: z.int().min(0),
  effectiveAt: instantSchema,
  stage: z.enum(LIFE_STAGES),
  care: z.enum(CARE_DEPENDENCIES),
  capabilities: capabilitySchema,
  certainty: z.enum(LIFE_DATE_CERTAINTIES),
});

const residentLifeSchema = z.strictObject({
  resident: brandedResident(),
  birth: birthSchema,
  position: positionSchema,
  transitions: z.array(transitionSchema),
});

/** Strict shape of the canonical life state; semantic checks run separately. */
export const villageLifeStateSchema = z.strictObject({
  formatVersion: z.literal(LIFE_FORMAT_VERSION),
  profile: z.literal(LIFE_PROFILE_VERSION),
  calendar: calendarSetSchema,
  since: instantSchema,
  instant: instantSchema,
  residents: z.array(residentLifeSchema),
});

const versionProbeSchema = z.object({ formatVersion: z.number() });

/**
 * Parses a serialized life state. An unknown format version is
 * `UNSUPPORTED_LIFE_VERSION`; any shape failure is `INVALID_LIFE_STATE`; a
 * semantically broken state returns the first typed check failure.
 */
export function parseVillageLifeState(raw: unknown): Result<VillageLifeState, LifeError> {
  const probe = versionProbeSchema.safeParse(raw);
  if (probe.success && probe.data.formatVersion !== LIFE_FORMAT_VERSION) {
    return err({ code: "UNSUPPORTED_LIFE_VERSION" });
  }
  const parsed = villageLifeStateSchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_LIFE_STATE" });
  return checkVillageLifeState(parsed.data);
}
