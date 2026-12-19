/**
 * Versioned shapes of the canonical village archive and its authorized
 * projections (ARQ-01). Data read from outside passes this shape schema and
 * then the semantic checks of `checkVillageArchive`; a failure is a typed
 * `ArchiveError` value, never a partially applied document.
 */
import { z } from "zod";

import { err, type Result } from "../domain/result.ts";
import type { ArchiveError, VillageArchive } from "./archive-types.ts";
import {
  ARCHIVE_ATTRIBUTES,
  ARCHIVE_AUTHORITIES,
  ARCHIVE_DIAGNOSTIC_CODES,
  ARCHIVE_FACT_KINDS,
  ARCHIVE_FORMAT_VERSION,
  ARCHIVE_ORIGINS,
  ARCHIVE_PERSPECTIVES,
  ARCHIVE_PROJECTION_VERSION,
  type ArchiveAlias,
  type ArchiveNewsId,
} from "./archive-types.ts";
import { checkVillageArchive } from "./archive-check.ts";
import { archiveFailure } from "./archive-shared.ts";
import type { HouseholdId, ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";
import { instantSchema } from "./schema.ts";

const residentIdSchema = z
  .int()
  .min(0)
  .transform((value) => (value + 0) as ResidentId);

const householdIdSchema = z
  .int()
  .min(0)
  .transform((value) => (value + 0) as HouseholdId);

const placeIdSchema = z
  .int()
  .min(0)
  .transform((value) => (value + 0) as VillagePlaceId);

const factIdSchema = z
  .int()
  .min(0)
  .transform((value) => (value + 0) as VillageFactId);

const newsIdSchema = z
  .int()
  .min(0)
  .transform((value) => (value + 0) as ArchiveNewsId);

const aliasSchema = z
  .int()
  .min(1)
  .transform((value) => (value + 0) as ArchiveAlias);

const originSchema = z.enum(ARCHIVE_ORIGINS);
const factKindSchema = z.enum(ARCHIVE_FACT_KINDS);
const attributeSchema = z.enum(ARCHIVE_ATTRIBUTES);
const authoritySchema = z.enum(ARCHIVE_AUTHORITIES);
const perspectiveSchema = z.enum(ARCHIVE_PERSPECTIVES);

const readerSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("RESIDENT"), resident: residentIdSchema }),
  z.strictObject({ kind: z.literal("ARCHIVIST") }),
]);

const authorSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("RESIDENT"), resident: residentIdSchema }),
  z.strictObject({ kind: z.literal("AUTHORITY"), authority: authoritySchema }),
]);

const subjectSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("RESIDENT"), resident: residentIdSchema }),
  z.strictObject({ kind: z.literal("HOUSEHOLD"), household: householdIdSchema }),
  z.strictObject({ kind: z.literal("PLACE"), place: placeIdSchema }),
  z.strictObject({ kind: z.literal("EVENT"), event: factIdSchema }),
  z.strictObject({ kind: z.literal("SELF") }),
]);

const fieldSchema = z.strictObject({
  attribute: attributeSchema,
  value: z.int(),
  origin: originSchema,
  subject: subjectSchema,
  cause: factIdSchema.nullable(),
  readers: z.array(readerSchema),
  visibleAt: instantSchema,
});

const factSchema = z.strictObject({
  id: factIdSchema,
  kind: factKindSchema,
  occurredAt: instantSchema,
  consolidatedAt: instantSchema,
  author: authorSchema,
  participants: z.array(residentIdSchema),
  causes: z.array(factIdSchema),
  generation: z.int().min(0),
  fields: z.array(fieldSchema).min(1),
});

const perceptionSchema = z.strictObject({
  observer: residentIdSchema,
  perspective: perspectiveSchema,
  perceivedAt: instantSchema,
});

const receiptSchema = z.strictObject({
  resident: residentIdSchema,
  receivedAt: instantSchema,
});

const allegedVersionSchema = z.strictObject({
  version: z.int().min(1),
  origin: originSchema,
});

const lineageSchema = z.strictObject({
  root: factIdSchema,
  parent: newsIdSchema.nullable(),
  depth: z.int().min(0),
});

const claimSchema = z.strictObject({
  attribute: attributeSchema,
  value: z.int(),
  origin: originSchema,
  subject: subjectSchema,
  cause: factIdSchema.nullable(),
  visibleAt: instantSchema,
});

const newsSchema = z.strictObject({
  id: newsIdSchema,
  occurrence: factIdSchema,
  perception: perceptionSchema,
  receipt: receiptSchema,
  allegedVersion: allegedVersionSchema,
  lineage: lineageSchema,
  claims: z.array(claimSchema).min(1),
});

const diagnosticSchema = z.strictObject({
  at: instantSchema,
  code: z.enum(ARCHIVE_DIAGNOSTIC_CODES),
  fact: factIdSchema.nullable(),
  news: newsIdSchema.nullable(),
  field: z.string().nullable(),
});

/** Shape of the canonical archive document; semantics are checked separately. */
export const villageArchiveSchema = z.strictObject({
  formatVersion: z.literal(ARCHIVE_FORMAT_VERSION),
  facts: z.array(factSchema),
  news: z.array(newsSchema),
  diagnostics: z.array(diagnosticSchema),
  nextFact: z.int().min(0),
  nextNews: z.int().min(0),
});

const projectedSubjectSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("RESIDENT"), resident: residentIdSchema }),
  z.strictObject({ kind: z.literal("HOUSEHOLD"), household: householdIdSchema }),
  z.strictObject({ kind: z.literal("PLACE"), place: placeIdSchema }),
  z.strictObject({ kind: z.literal("EVENT"), alias: aliasSchema }),
]);

const projectedFieldSchema = z.strictObject({
  attribute: attributeSchema,
  value: z.int(),
  origin: originSchema,
  subject: projectedSubjectSchema.nullable(),
  cause: aliasSchema.nullable(),
  visibleAt: instantSchema,
});

const projectedFactSchema = z.strictObject({
  alias: aliasSchema,
  kind: factKindSchema,
  occurredAt: instantSchema,
  author: authorSchema,
  participants: z.array(residentIdSchema),
  generation: z.int().min(0),
  causes: z.array(aliasSchema),
  fields: z.array(projectedFieldSchema),
});

const projectedClaimSchema = z.strictObject({
  attribute: attributeSchema,
  value: z.int(),
  origin: originSchema,
  subject: projectedSubjectSchema.nullable(),
  cause: aliasSchema.nullable(),
  visibleAt: instantSchema,
});

const projectedLineageSchema = z.strictObject({
  root: aliasSchema.nullable(),
  parent: aliasSchema.nullable(),
  depth: z.int().min(0),
});

const projectedNewsSchema = z.strictObject({
  alias: aliasSchema,
  occurrence: aliasSchema.nullable(),
  perception: perceptionSchema,
  receipt: receiptSchema,
  allegedVersion: allegedVersionSchema,
  lineage: projectedLineageSchema,
  claims: z.array(projectedClaimSchema),
});

/** Versioned shape of an authorized projection. */
export const archiveProjectionSchema = z.strictObject({
  projectionVersion: z.literal(ARCHIVE_PROJECTION_VERSION),
  observer: readerSchema,
  cut: instantSchema,
  facts: z.array(projectedFactSchema),
  news: z.array(projectedNewsSchema),
});

const versionProbeSchema = z.object({ formatVersion: z.number() });

/**
 * Parses a serialized archive: an unknown format version is
 * `UNSUPPORTED_ARCHIVE_VERSION`, a shape failure is `INVALID_ARCHIVE`, and a
 * semantically broken document returns the first failing reference or record.
 */
export function parseVillageArchive(raw: unknown): Result<VillageArchive, ArchiveError> {
  const probe = versionProbeSchema.safeParse(raw);
  if (probe.success && probe.data.formatVersion !== ARCHIVE_FORMAT_VERSION) {
    return err(archiveFailure("UNSUPPORTED_ARCHIVE_VERSION"));
  }
  const parsed = villageArchiveSchema.safeParse(raw);
  if (!parsed.success) return err(archiveFailure("INVALID_ARCHIVE"));
  return checkVillageArchive(parsed.data);
}
