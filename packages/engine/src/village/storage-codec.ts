/**
 * Canonical chunk and manifest codec of the local village storage (ARQ-03).
 * A block digest covers the versioned block body, including its payload size
 * and previous chain digest; a manifest confirmation covers the block
 * references and the previous root. Expected failures are values and leave the
 * input untouched.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { encodeUtf8 } from "../domain/utf8.ts";
import { canonicalize } from "../session/canonical.ts";
import { hashState } from "../session/hash.ts";
import { isDigest, isSafeNonNegative, isSafePositive } from "./checkpoint-shared.ts";
import {
  VILLAGE_STORAGE_FORMAT_VERSION,
  VILLAGE_STORAGE_ORIGIN,
  type VillageStorageBlock,
  type VillageStorageBlockBody,
  type VillageStorageBlockInput,
  type VillageStorageError,
  type VillageStorageErrorCode,
  type VillageStorageManifest,
  type VillageStorageManifestBody,
  type VillageStorageManifestInput,
} from "./storage-types.ts";

/** UTF-8 bytes of a payload string. */
export function storagePayloadBytes(payload: string): number {
  return encodeUtf8(payload).length;
}

/** UTF-8 bytes of the canonical serialization of a value. */
function canonicalBytes(value: unknown): number {
  return encodeUtf8(canonicalize(value)).length;
}

function storageFailure(
  code: VillageStorageErrorCode,
  extra: Omit<VillageStorageError, "code"> = {},
): VillageStorageError {
  return { code, ...extra };
}

/** Canonical digest of a block body, independent of object key order. */
export function villageStorageBlockDigest(body: VillageStorageBlockBody): string {
  return hashState({ kind: "village-storage-block", body });
}

/** Canonical confirmation of a manifest body, independent of object key order. */
export function villageStorageManifestSignature(body: VillageStorageManifestBody): string {
  return hashState({ kind: "village-storage-manifest", body });
}

function blockHeaderFailure(block: VillageStorageBlock): VillageStorageError | null {
  if (block.formatVersion !== VILLAGE_STORAGE_FORMAT_VERSION) {
    return storageFailure("UNSUPPORTED_STORAGE_VERSION", { version: block.formatVersion });
  }
  if (block.storageClass !== "HISTORY") {
    return storageFailure("STORAGE_CLASS_REFUSED", { field: "storageClass" });
  }
  if (!isSafeNonNegative(block.campaign)) {
    return storageFailure("INVALID_STORAGE_BLOCK", { field: "campaign" });
  }
  if (!isSafePositive(block.revision)) {
    return storageFailure("INVALID_STORAGE_BLOCK", { field: "revision" });
  }
  if (!isSafeNonNegative(block.sequence)) {
    return storageFailure("INVALID_STORAGE_BLOCK", { field: "sequence" });
  }
  if (!isDigest(block.previous)) {
    return storageFailure("INVALID_STORAGE_BLOCK", { field: "previous" });
  }
  if (block.payload.length === 0 || !isSafePositive(block.payloadBytes)) {
    return storageFailure("INVALID_STORAGE_BLOCK", { field: "payload" });
  }
  if (block.payloadBytes !== storagePayloadBytes(block.payload)) {
    return storageFailure("INVALID_STORAGE_BLOCK", { field: "payloadBytes" });
  }
  return null;
}

function blockDigestFailure(block: VillageStorageBlock): VillageStorageError | null {
  const { digest, ...body } = block;
  const expected = villageStorageBlockDigest(body);
  if (isDigest(digest) && digest === expected) return null;
  return storageFailure("STORAGE_BLOCK_UNCONFIRMED", {
    field: "digest",
    expected,
    actual: digest,
  });
}

/**
 * Validates one chunk: version, history class, sizes, payload bytes and its
 * canonical digest.
 */
export function checkVillageStorageBlock(
  block: VillageStorageBlock,
): Result<VillageStorageBlock, VillageStorageError> {
  const failure = blockHeaderFailure(block) ?? blockDigestFailure(block);
  return failure === null ? ok(block) : err(failure);
}

/**
 * Seals a chunk from its history payload: the codec derives `payloadBytes`
 * and the canonical digest.
 */
export function sealVillageStorageBlock(
  input: VillageStorageBlockInput,
): Result<VillageStorageBlock, VillageStorageError> {
  if (input.payload.length === 0) {
    return err(storageFailure("INVALID_STORAGE_BLOCK", { field: "payload" }));
  }
  const body: VillageStorageBlockBody = {
    formatVersion: VILLAGE_STORAGE_FORMAT_VERSION,
    storageClass: "HISTORY",
    campaign: input.campaign,
    revision: input.revision,
    sequence: input.sequence,
    previous: input.previous,
    payload: input.payload,
    payloadBytes: storagePayloadBytes(input.payload),
  };
  return checkVillageStorageBlock({ ...body, digest: villageStorageBlockDigest(body) });
}

function blockRefFailure(
  block: VillageStorageBlock,
  index: number,
  previous: string,
  expectedRevision: number,
  campaign: number,
): VillageStorageError | null {
  const checked = checkVillageStorageBlock(block);
  if (!checked.ok) return checked.error;
  if (block.campaign !== campaign) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "blocks", block: index });
  }
  if (block.revision !== expectedRevision) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "blocks", block: index });
  }
  if (block.sequence !== index) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "blocks", block: index });
  }
  if (block.previous !== previous) {
    return storageFailure("INVALID_STORAGE_MANIFEST", {
      field: "blocks",
      block: index,
      expected: previous,
      actual: block.previous,
    });
  }
  return null;
}

function blockRefsOf(input: VillageStorageManifestInput): Result<
  {
    readonly refs: readonly VillageStorageManifestBody["blocks"][number][];
    readonly root: string;
  },
  VillageStorageError
> {
  const headerFailure = manifestInputFailure(input);
  if (headerFailure !== null) return err(headerFailure);
  if (input.blocks.length === 0) {
    return err(storageFailure("INVALID_STORAGE_MANIFEST", { field: "blocks" }));
  }
  const revision = input.previousRevision + 1;
  const refs: VillageStorageManifestBody["blocks"][number][] = [];
  let previous = input.previousRoot;
  for (const [index, block] of input.blocks.entries()) {
    const failure = blockRefFailure(block, index, previous, revision, input.campaign);
    if (failure !== null) return err(failure);
    refs.push({
      sequence: block.sequence,
      previous: block.previous,
      digest: block.digest,
      payloadBytes: block.payloadBytes,
      blockBytes: canonicalBytes(block),
    });
    previous = block.digest;
  }
  return ok({ refs, root: previous });
}

function manifestInputFailure(input: VillageStorageManifestInput): VillageStorageError | null {
  if (!isSafeNonNegative(input.campaign)) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "campaign" });
  }
  if (!isSafeNonNegative(input.previousRevision)) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "previousRevision" });
  }
  if (!isDigest(input.previousRoot)) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "previousRoot" });
  }
  return null;
}

/**
 * Confirms one revision manifest from its sealed blocks. The chain starts at
 * `previousRoot` and ends at the last block digest.
 */
export function confirmVillageStorageManifest(
  input: VillageStorageManifestInput,
): Result<VillageStorageManifest, VillageStorageError> {
  const refs = blockRefsOf(input);
  if (!refs.ok) return refs;
  const body: VillageStorageManifestBody = {
    formatVersion: VILLAGE_STORAGE_FORMAT_VERSION,
    storageClass: "HISTORY",
    campaign: input.campaign,
    revision: input.previousRevision + 1,
    previousRevision: input.previousRevision,
    previousRoot: input.previousRoot,
    blocks: refs.value.refs,
    root: refs.value.root,
  };
  return checkVillageStorageManifest({
    ...body,
    confirmation: villageStorageManifestSignature(body),
  });
}

function manifestHeaderFailure(manifest: VillageStorageManifest): VillageStorageError | null {
  if (manifest.formatVersion !== VILLAGE_STORAGE_FORMAT_VERSION) {
    return storageFailure("UNSUPPORTED_STORAGE_VERSION", { version: manifest.formatVersion });
  }
  if (manifest.storageClass !== "HISTORY") {
    return storageFailure("STORAGE_CLASS_REFUSED", { field: "storageClass" });
  }
  if (!isSafeNonNegative(manifest.campaign)) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "campaign" });
  }
  if (!isSafePositive(manifest.revision) || !isSafeNonNegative(manifest.previousRevision)) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "revision" });
  }
  if (manifest.revision !== manifest.previousRevision + 1) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "revision" });
  }
  if (!isDigest(manifest.previousRoot)) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "previousRoot" });
  }
  if (manifest.previousRevision === 0 && manifest.previousRoot !== VILLAGE_STORAGE_ORIGIN) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "previousRoot" });
  }
  return null;
}

function manifestBlocksFailure(manifest: VillageStorageManifest): VillageStorageError | null {
  if (manifest.blocks.length === 0) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "blocks" });
  }
  let previous = manifest.previousRoot;
  for (const [index, block] of manifest.blocks.entries()) {
    if (!manifestBlockFailure(block, index, previous)) {
      return storageFailure("INVALID_STORAGE_MANIFEST", { field: "blocks", block: index });
    }
    previous = block.digest;
  }
  if (!isDigest(manifest.root) || manifest.root !== previous) {
    return storageFailure("INVALID_STORAGE_MANIFEST", { field: "root" });
  }
  return null;
}

function manifestBlockFailure(
  block: VillageStorageManifest["blocks"][number],
  index: number,
  previous: string,
): boolean {
  const fields =
    block.sequence === index &&
    isDigest(block.previous) &&
    block.previous === previous &&
    isDigest(block.digest) &&
    isSafeNonNegative(block.payloadBytes) &&
    isSafeNonNegative(block.blockBytes);
  return fields;
}

function manifestConfirmationFailure(manifest: VillageStorageManifest): VillageStorageError | null {
  const { confirmation, ...body } = manifest;
  const expected = villageStorageManifestSignature(body);
  if (isDigest(confirmation) && confirmation === expected) return null;
  return storageFailure("STORAGE_MANIFEST_UNCONFIRMED", {
    field: "confirmation",
    expected,
    actual: confirmation,
  });
}

/**
 * Validates a manifest: version, history class, revision sequence, block chain,
 * root and canonical confirmation.
 */
export function checkVillageStorageManifest(
  manifest: VillageStorageManifest,
): Result<VillageStorageManifest, VillageStorageError> {
  const failure =
    manifestHeaderFailure(manifest) ??
    manifestBlocksFailure(manifest) ??
    manifestConfirmationFailure(manifest);
  return failure === null ? ok(manifest) : err(failure);
}

function blockMatchesRef(
  block: VillageStorageBlock,
  ref: VillageStorageManifest["blocks"][number],
): boolean {
  return (
    block.sequence === ref.sequence &&
    block.previous === ref.previous &&
    block.digest === ref.digest &&
    block.payloadBytes === ref.payloadBytes &&
    canonicalBytes(block) === ref.blockBytes
  );
}

/**
 * Checks that a manifest and the full set of its sealed blocks agree. A
 * referenced block absent from `blocks` is `BLOCK_MISSING`; a changed block is
 * refused.
 */
export function checkVillageStorageRevision(
  manifest: VillageStorageManifest,
  blocks: readonly VillageStorageBlock[],
): Result<VillageStorageManifest, VillageStorageError> {
  const checked = checkVillageStorageManifest(manifest);
  if (!checked.ok) return checked;
  for (const ref of manifest.blocks) {
    const block = blocks.find((candidate) => candidate.digest === ref.digest);
    if (block === undefined) {
      return err(
        storageFailure("BLOCK_MISSING", {
          field: "blocks",
          block: ref.sequence,
          digest: ref.digest,
        }),
      );
    }
    const blockChecked = checkVillageStorageBlock(block);
    if (!blockChecked.ok) return blockChecked;
    if (!blockMatchesRef(blockChecked.value, ref)) {
      return err(
        storageFailure("INVALID_STORAGE_MANIFEST", { field: "blocks", block: ref.sequence }),
      );
    }
  }
  return ok(checked.value);
}
