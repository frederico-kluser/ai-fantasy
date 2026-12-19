/**
 * Atomic index and publication transition of the village storage (ARQ-03).
 * The index keeps the pointer of the last complete revision, the committed
 * revision summaries and the receipts used for idempotent resends. Publishing
 * verifies the expected revision and returns the new index without touching
 * any file; the server writes the manifest and swaps the index atomically.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { hashState } from "../session/hash.ts";
import { isDigest, isSafeNonNegative } from "./checkpoint-shared.ts";
import {
  VILLAGE_STORAGE_FORMAT_VERSION,
  VILLAGE_STORAGE_ORIGIN,
  type VillageStorageError,
  type VillageStorageIndex,
  type VillageStoragePointer,
  type VillageStoragePublication,
  type VillageStoragePublicationLookup,
  type VillageStoragePublicationRequest,
  type VillageStoragePublishInput,
  type VillageStorageReceipt,
  type VillageStorageReceiptEntry,
  type VillageStorageRevision,
} from "./storage-types.ts";
import { checkVillageStorageManifest } from "./storage-codec.ts";
import type { VillageCampaignId } from "./checkpoint-types.ts";

function compareStrings(first: string, second: string): number {
  return first === second ? 0 : first < second ? -1 : 1;
}

function storageFailure(
  code: VillageStorageError["code"],
  extra: Omit<VillageStorageError, "code"> = {},
): VillageStorageError {
  return { code, ...extra };
}

/** Empty index of a campaign before its first publication. */
export function emptyVillageStorageIndex(campaign: VillageCampaignId): VillageStorageIndex {
  return {
    formatVersion: VILLAGE_STORAGE_FORMAT_VERSION,
    campaign,
    pointer: null,
    revisions: [],
    receipts: [],
  };
}

/** Canonical digest of an idempotency key, stored instead of the key itself. */
export function villageStorageRequestKeyDigest(key: string): string {
  return hashState({ kind: "village-storage-request-key", key });
}

/** Canonical fingerprint of a publication request body. */
export function villageStoragePublicationFingerprint(
  request: VillageStoragePublicationRequest,
): string {
  return hashState({
    kind: "village-storage-publication",
    formatVersion: VILLAGE_STORAGE_FORMAT_VERSION,
    expectedRevision: request.expectedRevision,
    blockDigests: request.blockDigests,
  });
}

function revisionChainFailure(
  revision: VillageStorageRevision,
  previous: VillageStorageRevision | undefined,
): VillageStorageError | null {
  const expectedRevision = previous === undefined ? 1 : previous.revision + 1;
  const expectedRoot = previous === undefined ? VILLAGE_STORAGE_ORIGIN : previous.root;
  if (revision.revision !== expectedRevision) {
    return storageFailure("INVALID_STORAGE_INDEX", { field: "revisions" });
  }
  if (revision.previousRevision !== expectedRevision - 1) {
    return storageFailure("INVALID_STORAGE_INDEX", { field: "revisions" });
  }
  if (revision.previousRoot !== expectedRoot) {
    return storageFailure("INVALID_STORAGE_INDEX", { field: "revisions" });
  }
  return revisionFieldsFailure(revision);
}

function revisionFieldsFailure(revision: VillageStorageRevision): VillageStorageError | null {
  const fields = [
    isDigest(revision.root),
    isDigest(revision.manifest),
    Number.isSafeInteger(revision.blockCount),
    revision.blockCount >= 1,
    isSafeNonNegative(revision.payloadBytes),
    isSafeNonNegative(revision.blockBytes),
  ];
  return fields.every(Boolean)
    ? null
    : storageFailure("INVALID_STORAGE_INDEX", { field: "revisions" });
}

function revisionsFailure(
  revisions: readonly VillageStorageRevision[],
): VillageStorageError | null {
  for (const [index, revision] of revisions.entries()) {
    const failure = revisionChainFailure(revision, revisions[index - 1]);
    if (failure !== null) return failure;
  }
  return null;
}

function pointerFailure(
  pointer: VillageStoragePointer | null,
  revisions: readonly VillageStorageRevision[],
): VillageStorageError | null {
  const last = revisions[revisions.length - 1];
  if (last === undefined) {
    return pointer === null ? null : storageFailure("INVALID_STORAGE_INDEX", { field: "pointer" });
  }
  const matches =
    pointer !== null &&
    pointer.revision === last.revision &&
    pointer.root === last.root &&
    pointer.manifest === last.manifest;
  return matches ? null : storageFailure("INVALID_STORAGE_INDEX", { field: "pointer" });
}

function receiptFailure(
  receipt: VillageStorageReceipt,
  campaign: number,
  revisions: readonly VillageStorageRevision[],
): VillageStorageError | null {
  const revision = revisions.find((candidate) => candidate.revision === receipt.revision);
  if (revision === undefined) {
    return storageFailure("INVALID_STORAGE_INDEX", { field: "receipts" });
  }
  const fields = [
    receipt.formatVersion === VILLAGE_STORAGE_FORMAT_VERSION,
    receipt.storageClass === "HISTORY",
    receipt.campaign === campaign,
    receipt.expectedRevision === receipt.revision - 1,
    receipt.root === revision.root,
    receipt.manifest === revision.manifest,
    receipt.blockCount === revision.blockCount,
    receipt.payloadBytes === revision.payloadBytes,
    receipt.blockBytes === revision.blockBytes,
  ];
  return fields.every(Boolean)
    ? null
    : storageFailure("INVALID_STORAGE_INDEX", { field: "receipts" });
}

function receiptsFailure(index: VillageStorageIndex): VillageStorageError | null {
  for (const [position, entry] of index.receipts.entries()) {
    const before = index.receipts[position - 1];
    if (before !== undefined && compareStrings(before.keyDigest, entry.keyDigest) >= 0) {
      return storageFailure("INVALID_STORAGE_INDEX", { field: "receipts" });
    }
    if (!isDigest(entry.keyDigest) || !isDigest(entry.fingerprint)) {
      return storageFailure("INVALID_STORAGE_INDEX", { field: "receipts" });
    }
    const failure = receiptFailure(entry.receipt, index.campaign, index.revisions);
    if (failure !== null) return failure;
  }
  return null;
}

/**
 * Validates an index: dense revision summaries, the pointer to the last
 * complete revision and ordered receipts consistent with those revisions.
 */
export function checkVillageStorageIndex(
  index: VillageStorageIndex,
): Result<VillageStorageIndex, VillageStorageError> {
  if (index.formatVersion !== VILLAGE_STORAGE_FORMAT_VERSION) {
    return err(storageFailure("UNSUPPORTED_STORAGE_VERSION", { version: index.formatVersion }));
  }
  if (!isSafeNonNegative(index.campaign)) {
    return err(storageFailure("INVALID_STORAGE_INDEX", { field: "campaign" }));
  }
  const failure =
    revisionsFailure(index.revisions) ??
    pointerFailure(index.pointer, index.revisions) ??
    receiptsFailure(index);
  return failure === null ? ok(index) : err(failure);
}

function requestFailure(request: VillageStoragePublicationRequest): VillageStorageError | null {
  if (!isSafeNonNegative(request.expectedRevision)) {
    return storageFailure("INVALID_STORAGE_REQUEST", { field: "expectedRevision" });
  }
  if (request.blockDigests.length === 0) {
    return storageFailure("INVALID_STORAGE_REQUEST", { field: "blockDigests" });
  }
  if (request.blockDigests.some((digest) => !isDigest(digest))) {
    return storageFailure("INVALID_STORAGE_REQUEST", { field: "blockDigests" });
  }
  return null;
}

function existingEntry(
  index: VillageStorageIndex,
  keyDigest: string,
  fingerprint: string,
): VillageStoragePublicationLookup | null {
  const entry = index.receipts.find((candidate) => candidate.keyDigest === keyDigest);
  if (entry === undefined) return null;
  return entry.fingerprint === fingerprint
    ? { status: "FOUND", receipt: entry.receipt }
    : { status: "CONFLICT" };
}

/**
 * Looks up a publication request: a known key with the same body returns the
 * authorized receipt; the same key with another body is a conflict; a request
 * behind the published revision is a stale revision conflict.
 */
export function lookupVillageStoragePublication(
  index: VillageStorageIndex,
  requestKey: string,
  request: VillageStoragePublicationRequest,
): VillageStoragePublicationLookup {
  const checked = checkVillageStorageIndex(index);
  if (!checked.ok) return { status: "INVALID", error: checked.error };
  const invalid =
    requestFailure(request) ??
    (requestKey.length === 0
      ? storageFailure("INVALID_STORAGE_REQUEST", { field: "requestKey" })
      : null);
  if (invalid !== null) return { status: "INVALID", error: invalid };
  const keyDigest = villageStorageRequestKeyDigest(requestKey);
  const fingerprint = villageStoragePublicationFingerprint(request);
  const known = existingEntry(index, keyDigest, fingerprint);
  if (known !== null) return known;
  const current = index.pointer?.revision ?? 0;
  if (current !== request.expectedRevision) {
    return {
      status: "STALE",
      error: storageFailure("REVISION_CONFLICT", {
        expected: String(request.expectedRevision),
        actual: String(current),
      }),
    };
  }
  return { status: "NONE" };
}

function manifestBlocksMatch(
  manifest: VillageStoragePublishInput["manifest"],
  request: VillageStoragePublicationRequest,
): VillageStorageError | null {
  const position = request.blockDigests.findIndex(
    (digest, index) => manifest.blocks[index]?.digest !== digest,
  );
  if (position >= 0) {
    const digest = request.blockDigests[position] ?? "";
    return storageFailure("BLOCK_MISSING", { field: "blocks", block: position, digest });
  }
  if (manifest.blocks.length !== request.blockDigests.length) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "blocks" });
  }
  return null;
}

function manifestAgainstIndexFailure(
  index: VillageStorageIndex,
  manifest: VillageStoragePublishInput["manifest"],
  request: VillageStoragePublicationRequest,
): VillageStorageError | null {
  if (manifest.campaign !== index.campaign) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "campaign" });
  }
  if (
    manifest.revision !== request.expectedRevision + 1 ||
    manifest.previousRevision !== request.expectedRevision
  ) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "revision" });
  }
  const previousRoot = index.pointer?.root ?? VILLAGE_STORAGE_ORIGIN;
  if (manifest.previousRoot !== previousRoot) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "previousRoot" });
  }
  return manifestBlocksMatch(manifest, request);
}

function revisionOf(manifest: VillageStoragePublishInput["manifest"]): VillageStorageRevision {
  return {
    revision: manifest.revision,
    previousRevision: manifest.previousRevision,
    previousRoot: manifest.previousRoot,
    root: manifest.root,
    manifest: manifest.confirmation,
    blockCount: manifest.blocks.length,
    payloadBytes: manifest.blocks.reduce((sum, block) => sum + block.payloadBytes, 0),
    blockBytes: manifest.blocks.reduce((sum, block) => sum + block.blockBytes, 0),
  };
}

function receiptOf(
  index: VillageStorageIndex,
  request: VillageStoragePublicationRequest,
  revision: VillageStorageRevision,
): VillageStorageReceipt {
  return {
    formatVersion: VILLAGE_STORAGE_FORMAT_VERSION,
    storageClass: "HISTORY",
    campaign: index.campaign,
    revision: revision.revision,
    expectedRevision: request.expectedRevision,
    root: revision.root,
    manifest: revision.manifest,
    blockCount: revision.blockCount,
    payloadBytes: revision.payloadBytes,
    blockBytes: revision.blockBytes,
  };
}

function withReceipt(
  index: VillageStorageIndex,
  entry: VillageStorageReceiptEntry,
): VillageStorageIndex {
  const receipts = [...index.receipts, entry].sort((first, second) =>
    compareStrings(first.keyDigest, second.keyDigest),
  );
  return { ...index, receipts };
}

/**
 * Publishes one confirmed manifest into the index when its request matches the
 * expected revision. A replay with the same key and body returns the stored
 * receipt and index; a conflict or stale revision leaves the input index
 * untouched.
 */
export function publishVillageStorageRevision(
  input: VillageStoragePublishInput,
): Result<VillageStoragePublication, VillageStorageError> {
  const index = checkVillageStorageIndex(input.index);
  if (!index.ok) return index;
  const manifest = checkVillageStorageManifest(input.manifest);
  if (!manifest.ok) return manifest;
  const lookup = lookupVillageStoragePublication(index.value, input.requestKey, input.request);
  if (lookup.status === "FOUND") {
    return ok({ index: index.value, receipt: lookup.receipt, reused: true });
  }
  if (lookup.status === "CONFLICT") {
    return err(storageFailure("IDEMPOTENCY_CONFLICT"));
  }
  if (lookup.status !== "NONE") return err(lookup.error);
  const mismatch = manifestAgainstIndexFailure(index.value, manifest.value, input.request);
  if (mismatch !== null) return err(mismatch);
  const revision = revisionOf(manifest.value);
  const receipt = receiptOf(index.value, input.request, revision);
  const entry: VillageStorageReceiptEntry = {
    keyDigest: villageStorageRequestKeyDigest(input.requestKey),
    fingerprint: villageStoragePublicationFingerprint(input.request),
    receipt,
  };
  const next: VillageStorageIndex = {
    ...withReceipt(
      {
        ...index.value,
        pointer: {
          revision: revision.revision,
          root: revision.root,
          manifest: revision.manifest,
        },
        revisions: [...index.value.revisions, revision],
      },
      entry,
    ),
  };
  return ok({ index: next, receipt, reused: false });
}
