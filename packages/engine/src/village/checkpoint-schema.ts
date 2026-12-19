/**
 * Versioned shapes and text codec of the village checkpoint, its log segments
 * and its confirmed manifest (ARQ-02). Outside data is probed for its version
 * and required fields before the strict schema and semantic checks run. An
 * omitted agenda or version is `INCOMPLETE_CHECKPOINT`; another version is
 * refused before use. Canonical text is the same JSON text used by the state
 * hash, so equal values always encode to the same bytes.
 */
import { z } from "zod";

import { err, ok, type Result } from "../domain/result.ts";
import { canonicalize } from "../session/canonical.ts";
import type { Instant } from "./calendar.ts";
import {
  CHECKPOINT_FORMAT_VERSION,
  VILLAGE_LOG_FORMAT_VERSION,
  VILLAGE_MANIFEST_FORMAT_VERSION,
  VILLAGE_SEGMENT_MAX_RECORDS,
  type VillageCampaignId,
  type VillageCheckpoint,
  type VillageCheckpointError,
  type VillageLogSegment,
  type VillageManifest,
} from "./checkpoint-types.ts";
import { checkpointFailure, isRecord } from "./checkpoint-shared.ts";
import { checkVillageCheckpoint } from "./checkpoint-document.ts";
import { checkVillageLogSegment, checkVillageManifest } from "./checkpoint-segment.ts";
import {
  counterSchema,
  digestSchema,
  logRecordSchema,
  scheduleAgendaSchema,
  transactionStateSchema,
} from "./checkpoint-state-schema.ts";
import { TRANSACTION_INT_MAX } from "./transaction-types.ts";

const nonNegInt = z.int().min(0);
const positiveInt = z.int().min(1);
const campaignSchema = nonNegInt.transform((value) => value as VillageCampaignId);
const clockSchema = z
  .int()
  .min(0)
  .max(TRANSACTION_INT_MAX)
  .transform((value) => value as Instant);
const versionsSchema = z.strictObject({
  engine: z.string().min(1),
  archive: nonNegInt,
  draws: nonNegInt,
  log: nonNegInt,
});
const positionSchema = z.strictObject({
  records: nonNegInt,
  root: digestSchema,
});
const archivePositionSchema = z.strictObject({
  nextFact: nonNegInt,
  nextNews: nonNegInt,
  diagnostics: nonNegInt,
});

const checkpointSchema = z.strictObject({
  formatVersion: z.literal(CHECKPOINT_FORMAT_VERSION),
  campaign: campaignSchema,
  clock: clockSchema,
  transaction: transactionStateSchema,
  agenda: scheduleAgendaSchema,
  counters: z.array(counterSchema),
  paused: z.boolean(),
  position: positionSchema,
  archive: archivePositionSchema,
  versions: versionsSchema,
  signature: digestSchema,
});

const segmentSchema = z.strictObject({
  formatVersion: z.literal(VILLAGE_LOG_FORMAT_VERSION),
  sequence: nonNegInt,
  first: positiveInt,
  last: positiveInt,
  previous: digestSchema,
  records: z.array(logRecordSchema).min(1).max(VILLAGE_SEGMENT_MAX_RECORDS),
  digest: digestSchema,
});

const manifestSegmentSchema = z.strictObject({
  sequence: nonNegInt,
  first: positiveInt,
  last: positiveInt,
  previous: digestSchema,
  digest: digestSchema,
});
const checkpointRefSchema = z.strictObject({
  position: positionSchema,
  signature: digestSchema,
});
const manifestSchema = z.strictObject({
  formatVersion: z.literal(VILLAGE_MANIFEST_FORMAT_VERSION),
  campaign: campaignSchema,
  versions: versionsSchema,
  checkpoints: z.array(checkpointRefSchema),
  segments: z.array(manifestSegmentSchema),
  root: digestSchema,
  confirmation: digestSchema,
});

function omitted(raw: Readonly<Record<string, unknown>>, field: string): boolean {
  return !(field in raw);
}

/**
 * Parses a serialized checkpoint. Missing `formatVersion`, `agenda` or
 * `versions` is `INCOMPLETE_CHECKPOINT`; any other version is
 * `UNSUPPORTED_CHECKPOINT_VERSION`; shape errors are `INVALID_CHECKPOINT` and
 * semantic errors keep their specific code.
 */
export function parseVillageCheckpoint(
  raw: unknown,
): Result<VillageCheckpoint, VillageCheckpointError> {
  if (!isRecord(raw)) return err(checkpointFailure("INVALID_CHECKPOINT", { field: "document" }));
  for (const field of ["formatVersion", "agenda", "versions"]) {
    if (omitted(raw, field)) {
      return err(checkpointFailure("INCOMPLETE_CHECKPOINT", { field }));
    }
  }
  const version = raw.formatVersion;
  if (typeof version === "number" && version !== CHECKPOINT_FORMAT_VERSION) {
    return err(checkpointFailure("UNSUPPORTED_CHECKPOINT_VERSION", { version }));
  }
  const parsed = checkpointSchema.safeParse(raw);
  if (!parsed.success) return err(checkpointFailure("INVALID_CHECKPOINT"));
  return checkVillageCheckpoint(parsed.data);
}

/** Parses one log page; an unknown segment version is refused before shape. */
export function parseVillageLogSegment(
  raw: unknown,
): Result<VillageLogSegment, VillageCheckpointError> {
  if (!isRecord(raw)) return err(checkpointFailure("INVALID_LOG_SEGMENT", { field: "document" }));
  if (omitted(raw, "formatVersion")) {
    return err(checkpointFailure("INVALID_LOG_SEGMENT", { field: "formatVersion" }));
  }
  const version = raw.formatVersion;
  if (typeof version === "number" && version !== VILLAGE_LOG_FORMAT_VERSION) {
    return err(checkpointFailure("UNSUPPORTED_LOG_VERSION", { version }));
  }
  const parsed = segmentSchema.safeParse(raw);
  if (!parsed.success) return err(checkpointFailure("INVALID_LOG_SEGMENT"));
  return checkVillageLogSegment(parsed.data);
}

/**
 * Parses a confirmed manifest. A missing confirmation is
 * `MANIFEST_UNCONFIRMED`, an unknown version is `UNSUPPORTED_MANIFEST_VERSION`
 * and a bad chain or signature is refused by the semantic check.
 */
export function parseVillageManifest(
  raw: unknown,
): Result<VillageManifest, VillageCheckpointError> {
  if (!isRecord(raw)) return err(checkpointFailure("INVALID_MANIFEST", { field: "document" }));
  if (omitted(raw, "formatVersion")) {
    return err(checkpointFailure("INVALID_MANIFEST", { field: "formatVersion" }));
  }
  const version = raw.formatVersion;
  if (typeof version === "number" && version !== VILLAGE_MANIFEST_FORMAT_VERSION) {
    return err(checkpointFailure("UNSUPPORTED_MANIFEST_VERSION", { version }));
  }
  if (omitted(raw, "confirmation")) {
    return err(checkpointFailure("MANIFEST_UNCONFIRMED", { field: "confirmation" }));
  }
  const parsed = manifestSchema.safeParse(raw);
  if (!parsed.success) return err(checkpointFailure("INVALID_MANIFEST"));
  return checkVillageManifest(parsed.data);
}

/** Canonical JSON text of a valid checkpoint. */
export function encodeVillageCheckpoint(
  checkpoint: VillageCheckpoint,
): Result<string, VillageCheckpointError> {
  const checked = checkVillageCheckpoint(checkpoint);
  if (!checked.ok) return checked;
  return ok(canonicalize(checked.value));
}

/** Decodes canonical or formatted JSON text into a checked checkpoint. */
export function decodeVillageCheckpoint(
  text: string,
): Result<VillageCheckpoint, VillageCheckpointError> {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return err(checkpointFailure("INVALID_CHECKPOINT", { field: "text" }));
  }
  return parseVillageCheckpoint(value);
}

/** Canonical JSON text of a valid log page. */
export function encodeVillageLogSegment(
  segment: VillageLogSegment,
): Result<string, VillageCheckpointError> {
  const checked = checkVillageLogSegment(segment);
  if (!checked.ok) return checked;
  return ok(canonicalize(checked.value));
}

/** Decodes canonical or formatted JSON text into a checked log page. */
export function decodeVillageLogSegment(
  text: string,
): Result<VillageLogSegment, VillageCheckpointError> {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return err(checkpointFailure("INVALID_LOG_SEGMENT", { field: "text" }));
  }
  return parseVillageLogSegment(value);
}

/** Canonical JSON text of a valid confirmed manifest. */
export function encodeVillageManifest(
  manifest: VillageManifest,
): Result<string, VillageCheckpointError> {
  const checked = checkVillageManifest(manifest);
  if (!checked.ok) return checked;
  return ok(canonicalize(checked.value));
}

/** Decodes canonical or formatted JSON text into a checked manifest. */
export function decodeVillageManifest(
  text: string,
): Result<VillageManifest, VillageCheckpointError> {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return err(checkpointFailure("INVALID_MANIFEST", { field: "text" }));
  }
  return parseVillageManifest(value);
}
