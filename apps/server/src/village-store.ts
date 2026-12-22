/**
 * Publication layer of the village storage (ARQ-03): serializes one campaign,
 * recovers an authorized receipt for the same key and body, verifies the
 * expected revision and writes the manifest before swapping the atomic index.
 * A conflict or stale revision returns a typed error and leaves the previous
 * index untouched.
 */
import {
  canonicalize,
  confirmVillageStorageManifest,
  lookupVillageStoragePublication,
  publishVillageStorageRevision,
  VILLAGE_STORAGE_ORIGIN,
  type VillageCampaignId,
  type VillageStorageBlock,
  type VillageStorageIndex,
  type VillageStorageManifest,
  type VillageStoragePublicationLookup,
  type VillageStoragePublicationRequest,
  type VillageStorageReceipt,
} from "@ai-fantasy/engine";

import type { AtomicWriteIo } from "./atomic-write.ts";
import {
  campaignPaths,
  createStoreContext,
  putBlock,
  readBlock,
  readIndex,
  readRevisionChain,
  storeFailure,
  writeText,
  type ReadBlockResult,
  type StoreContext,
  type StoredBlockResult,
  type VillageStoreError,
} from "./village-block-repository.ts";
import type { Result } from "./result.ts";

export type {
  ReadBlockResult,
  StoredBlockResult,
  VillageStoreError,
} from "./village-block-repository.ts";

/** Options of {@link createVillageStorageStore}. */
export interface VillageStorageStoreOptions {
  /** Largest decompressed block accepted by this store (`SESSION_BODY_LIMIT_BYTES`). */
  readonly maxBlockBytes: number;
  readonly io?: AtomicWriteIo;
}

/** Outcome of a publication request. */
export interface PublishResult {
  readonly receipt: VillageStorageReceipt;
  readonly reused: boolean;
}

/** The block repository and atomic index of the village storage. */
export interface VillageStorageStore {
  readonly putBlock: (
    campaign: VillageCampaignId,
    block: VillageStorageBlock,
    text: string,
  ) => Promise<Result<StoredBlockResult, VillageStoreError>>;
  readonly readBlock: (
    campaign: VillageCampaignId,
    digest: string,
  ) => Promise<Result<ReadBlockResult | undefined, VillageStoreError>>;
  readonly readIndex: (
    campaign: VillageCampaignId,
  ) => Promise<Result<VillageStorageIndex, VillageStoreError>>;
  readonly readRevisionChain: (
    campaign: VillageCampaignId,
    revision: number,
  ) => Promise<Result<readonly VillageStorageManifest[], VillageStoreError>>;
  readonly publishRevision: (
    campaign: VillageCampaignId,
    requestKey: string,
    request: VillageStoragePublicationRequest,
  ) => Promise<Result<PublishResult, VillageStoreError>>;
}

function lookupResult(
  lookup: VillageStoragePublicationLookup,
): Result<PublishResult, VillageStoreError> | null {
  if (lookup.status === "FOUND") {
    return { ok: true, value: { receipt: lookup.receipt, reused: true } };
  }
  if (lookup.status === "CONFLICT") {
    return { ok: false, error: { code: "IDEMPOTENCY_CONFLICT" } };
  }
  if (lookup.status === "NONE") return null;
  return { ok: false, error: lookup.error };
}

async function requestedBlocks(
  ctx: StoreContext,
  campaign: VillageCampaignId,
  digests: readonly string[],
): Promise<Result<readonly VillageStorageBlock[], VillageStoreError>> {
  const blocks: VillageStorageBlock[] = [];
  for (const digest of digests) {
    const read = await readBlock(ctx, campaign, digest);
    if (!read.ok) return read;
    if (read.value === undefined) {
      return { ok: false, error: { code: "BLOCK_MISSING", digest, field: "blocks" } };
    }
    blocks.push(read.value.block);
  }
  return { ok: true, value: blocks };
}

/** Install a verified manifest and then its index while holding the appropriate write queue. */
export async function writePublication(
  ctx: StoreContext,
  campaign: VillageCampaignId,
  manifest: VillageStorageManifest,
  published: {
    readonly index: VillageStorageIndex;
    readonly receipt: VillageStorageReceipt;
  },
): Promise<Result<PublishResult, VillageStoreError>> {
  const paths = campaignPaths(ctx, campaign);
  const manifestWrite = await writeText(
    ctx,
    paths.manifest(manifest.revision),
    `${canonicalize(manifest)}\n`,
  );
  if (!manifestWrite.ok) return { ok: false, error: storeFailure("STORAGE_BUSY") };
  const indexWrite = await writeText(ctx, paths.index, `${canonicalize(published.index)}\n`);
  if (!indexWrite.ok) return { ok: false, error: storeFailure("STORAGE_BUSY") };
  return { ok: true, value: { receipt: published.receipt, reused: false } };
}

async function publishIndexedRevision(
  ctx: StoreContext,
  campaign: VillageCampaignId,
  index: VillageStorageIndex,
  requestKey: string,
  request: VillageStoragePublicationRequest,
): Promise<Result<PublishResult, VillageStoreError>> {
  const blocks = await requestedBlocks(ctx, campaign, request.blockDigests);
  if (!blocks.ok) return blocks;
  const manifest = confirmVillageStorageManifest({
    campaign,
    previousRevision: request.expectedRevision,
    previousRoot: index.pointer?.root ?? VILLAGE_STORAGE_ORIGIN,
    blocks: blocks.value,
  });
  if (!manifest.ok) return manifest;
  const published = publishVillageStorageRevision({
    index,
    requestKey,
    request,
    manifest: manifest.value,
  });
  if (!published.ok) return published;
  if (published.value.reused) {
    return { ok: true, value: { receipt: published.value.receipt, reused: true } };
  }
  return writePublication(ctx, campaign, manifest.value, published.value);
}

function publishRevision(
  ctx: StoreContext,
  campaign: VillageCampaignId,
  requestKey: string,
  request: VillageStoragePublicationRequest,
): Promise<Result<PublishResult, VillageStoreError>> {
  return ctx.campaignQueue(`village-campaign:${String(campaign)}`, async () => {
    const index = await readIndex(ctx, campaign);
    if (!index.ok) return index;
    const lookup = lookupVillageStoragePublication(index.value, requestKey, request);
    const known = lookupResult(lookup);
    if (known !== null) return known;
    return publishIndexedRevision(ctx, campaign, index.value, requestKey, request);
  });
}

/**
 * Creates the village storage repository for `dataDir`. `io` replaces the atomic
 * file layer in tests; `maxBlockBytes` bounds decompression on read and upload.
 */
export function createVillageStorageStore(
  dataDir: string,
  options: VillageStorageStoreOptions,
): VillageStorageStore {
  const ctx = createStoreContext(dataDir, options);
  return {
    putBlock: (campaign, block, text) => putBlock(ctx, campaign, block, text),
    readBlock: (campaign, digest) => readBlock(ctx, campaign, digest),
    readIndex: (campaign) => readIndex(ctx, campaign),
    readRevisionChain: (campaign, revision) => readRevisionChain(ctx, campaign, revision),
    publishRevision: (campaign, requestKey, request) =>
      publishRevision(ctx, campaign, requestKey, request),
  };
}
