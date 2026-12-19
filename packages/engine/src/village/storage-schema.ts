/**
 * Strict external shapes and parsers of the village storage (ARQ-03). Outside
 * data is probed for its version and storage class before the strict schema
 * and the canonical checks run; no unknown field or version gets a permissive
 * reading.
 */
import { z } from "zod";

import { err, type Result } from "../domain/result.ts";
import { isRecord } from "./checkpoint-shared.ts";
import type { VillageCampaignId } from "./checkpoint-types.ts";
import {
  VILLAGE_STORAGE_FORMAT_VERSION,
  type VillageStorageBlock,
  type VillageStorageError,
  type VillageStorageIndex,
  type VillageStorageManifest,
} from "./storage-types.ts";
import { checkVillageStorageBlock, checkVillageStorageManifest } from "./storage-codec.ts";
import { checkVillageStorageIndex } from "./storage-index.ts";

const nonNegInt = z.int().min(0);
const positiveInt = z.int().min(1);
const digestSchema = z.string().regex(/^[0-9a-f]{16}$/);
const campaignSchema = nonNegInt.transform((value) => value as VillageCampaignId);
const historyClass = z.literal("HISTORY");

const blockSchema = z.strictObject({
  formatVersion: z.literal(VILLAGE_STORAGE_FORMAT_VERSION),
  storageClass: historyClass,
  campaign: campaignSchema,
  revision: positiveInt,
  sequence: nonNegInt,
  previous: digestSchema,
  payload: z.string().min(1),
  payloadBytes: positiveInt,
  digest: digestSchema,
});

const blockRefSchema = z.strictObject({
  sequence: nonNegInt,
  previous: digestSchema,
  digest: digestSchema,
  payloadBytes: nonNegInt,
  blockBytes: nonNegInt,
});

const manifestSchema = z.strictObject({
  formatVersion: z.literal(VILLAGE_STORAGE_FORMAT_VERSION),
  storageClass: historyClass,
  campaign: campaignSchema,
  revision: positiveInt,
  previousRevision: nonNegInt,
  previousRoot: digestSchema,
  blocks: z.array(blockRefSchema).min(1),
  root: digestSchema,
  confirmation: digestSchema,
});

const pointerSchema = z.strictObject({
  revision: positiveInt,
  root: digestSchema,
  manifest: digestSchema,
});

const revisionSchema = z.strictObject({
  revision: positiveInt,
  previousRevision: nonNegInt,
  previousRoot: digestSchema,
  root: digestSchema,
  manifest: digestSchema,
  blockCount: positiveInt,
  payloadBytes: nonNegInt,
  blockBytes: nonNegInt,
});

const receiptSchema = z.strictObject({
  formatVersion: z.literal(VILLAGE_STORAGE_FORMAT_VERSION),
  storageClass: historyClass,
  campaign: campaignSchema,
  revision: positiveInt,
  expectedRevision: nonNegInt,
  root: digestSchema,
  manifest: digestSchema,
  blockCount: positiveInt,
  payloadBytes: nonNegInt,
  blockBytes: nonNegInt,
});

const receiptEntrySchema = z.strictObject({
  keyDigest: digestSchema,
  fingerprint: digestSchema,
  receipt: receiptSchema,
});

const indexSchema = z.strictObject({
  formatVersion: z.literal(VILLAGE_STORAGE_FORMAT_VERSION),
  campaign: campaignSchema,
  pointer: pointerSchema.nullable(),
  revisions: z.array(revisionSchema),
  receipts: z.array(receiptEntrySchema),
});

function storageFailure(
  code: VillageStorageError["code"],
  extra: Omit<VillageStorageError, "code"> = {},
): VillageStorageError {
  return { code, ...extra };
}

function versionFailure(raw: Readonly<Record<string, unknown>>, code: VillageStorageError["code"]) {
  if (!("formatVersion" in raw)) {
    return storageFailure(code, { field: "formatVersion" });
  }
  const version = raw.formatVersion;
  if (typeof version === "number" && version !== VILLAGE_STORAGE_FORMAT_VERSION) {
    return storageFailure("UNSUPPORTED_STORAGE_VERSION", { version });
  }
  return null;
}

function classFailure(raw: Readonly<Record<string, unknown>>): VillageStorageError | null {
  if (raw.storageClass !== undefined && raw.storageClass !== "HISTORY") {
    return storageFailure("STORAGE_CLASS_REFUSED", { field: "storageClass" });
  }
  return null;
}

/**
 * Parses one chunk. A missing version or class is an invalid block, another
 * version is refused before shape and a non-history class is
 * `STORAGE_CLASS_REFUSED`.
 */
export function parseVillageStorageBlock(
  raw: unknown,
): Result<VillageStorageBlock, VillageStorageError> {
  if (!isRecord(raw)) {
    return err(storageFailure("INVALID_STORAGE_BLOCK", { field: "document" }));
  }
  const header = versionFailure(raw, "INVALID_STORAGE_BLOCK") ?? classFailure(raw);
  if (header !== null) return err(header);
  const parsed = blockSchema.safeParse(raw);
  if (!parsed.success) return err(storageFailure("INVALID_STORAGE_BLOCK"));
  return checkVillageStorageBlock(parsed.data);
}

/**
 * Parses a revision manifest. A missing confirmation is
 * `STORAGE_MANIFEST_UNCONFIRMED`, another version is refused before shape and
 * a non-history class is refused.
 */
export function parseVillageStorageManifest(
  raw: unknown,
): Result<VillageStorageManifest, VillageStorageError> {
  if (!isRecord(raw)) {
    return err(storageFailure("INVALID_STORAGE_MANIFEST", { field: "document" }));
  }
  const header = versionFailure(raw, "INVALID_STORAGE_MANIFEST") ?? classFailure(raw);
  if (header !== null) return err(header);
  if (!("confirmation" in raw)) {
    return err(storageFailure("STORAGE_MANIFEST_UNCONFIRMED", { field: "confirmation" }));
  }
  const parsed = manifestSchema.safeParse(raw);
  if (!parsed.success) return err(storageFailure("INVALID_STORAGE_MANIFEST"));
  return checkVillageStorageManifest(parsed.data);
}

/** Parses the atomic campaign index; an unknown version is refused before shape. */
export function parseVillageStorageIndex(
  raw: unknown,
): Result<VillageStorageIndex, VillageStorageError> {
  if (!isRecord(raw)) {
    return err(storageFailure("INVALID_STORAGE_INDEX", { field: "document" }));
  }
  const header = versionFailure(raw, "INVALID_STORAGE_INDEX");
  if (header !== null) return err(header);
  const parsed = indexSchema.safeParse(raw);
  if (!parsed.success) return err(storageFailure("INVALID_STORAGE_INDEX"));
  return checkVillageStorageIndex(parsed.data);
}

/** Schema of an index, exposed for callers that build documents in memory. */
export const villageStorageIndexSchema = indexSchema;

/** Schema of a manifest, exposed for callers that build documents in memory. */
export const villageStorageManifestSchema = manifestSchema;

/** Schema of a block, exposed for callers that build documents in memory. */
export const villageStorageBlockSchema = blockSchema;
