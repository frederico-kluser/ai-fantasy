/** Strict input shapes for the family graph. Semantic replay follows decoding (ADR 0050). */
import { z } from "zod";

import { BP_MAX, toBp } from "../domain/bp.ts";
import { drawKeySchema, drawReceiptSchema } from "./checkpoint-state-schema.ts";
import {
  FAMILY_FORMAT_VERSION,
  FAMILY_LINK_KINDS,
  FAMILY_PROFILE_VERSION,
} from "./family-types.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";
import { instantSchema } from "./schema.ts";

// Nonnegative safe integers earn the id brands. Replay checks actual references.
const resident = z
  .int()
  .min(0)
  .transform((id) => (id + 0) as ResidentId);
const fact = z
  .int()
  .min(0)
  .transform((id) => (id + 0) as VillageFactId);
const bp = z.int().min(0).max(BP_MAX).transform(toBp);

const ancestry = z.strictObject({ kind: z.literal("PARENT"), parent: resident, child: resident });

/** Opening data cannot supply a final disposition or a social outcome. */
export const familySeedSchema = z.strictObject({ key: drawKeySchema, ancestry: z.array(ancestry) });

/** A role opens with its own fact and ends only by an explicit reference to it. */
export const familyEventsSchema = z.array(
  z.discriminatedUnion("kind", [
    z.strictObject({
      kind: z.enum(FAMILY_LINK_KINDS),
      source: resident,
      target: resident,
      fact,
      at: instantSchema,
    }),
    z.strictObject({ kind: z.literal("END"), link: fact, fact, at: instantSchema }),
  ]),
);

const sensitivity = z.strictObject({ origin: bp, receipt: drawReceiptSchema, value: bp });
const variation = z.strictObject({ resident, novelty: sensitivity, rhythm: sensitivity });

/** A family document is closed to any undeclared field, including presentation data. */
export const villageFamilySchema = familySeedSchema.extend({
  formatVersion: z.literal(FAMILY_FORMAT_VERSION),
  profile: z.literal(FAMILY_PROFILE_VERSION),
  cohort: z.string().regex(/^[0-9a-f]{16}$/),
  arrivals: z.array(z.strictObject({ resident, at: instantSchema })).optional(),
  since: instantSchema,
  instant: instantSchema,
  variation: z.array(variation),
  events: familyEventsSchema,
});

/** Probes versions before reporting a malformed shape. */
export const familyVersionProbe = z.object({ formatVersion: z.number(), profile: z.number() });
