/**
 * Shared helpers of the ARQ-03 storage tests: synthetic blocks, manifests,
 * publication requests and the unwraps of the engine results.
 */
import {
  confirmVillageStorageManifest,
  emptyVillageStorageIndex,
  publishVillageStorageRevision,
  sealVillageStorageBlock,
  VILLAGE_STORAGE_ORIGIN,
  type VillageStorageBlock,
  type VillageStorageIndex,
  type VillageStorageManifest,
  type VillageStoragePublication,
  type VillageStoragePublicationRequest,
} from "../../src/village/storage.ts";
import type { VillageCampaignId } from "../../src/village/checkpoint-types.ts";
import type { Result } from "../../src/domain/result.ts";

export const STORAGE_CAMPAIGN = 7 as VillageCampaignId;

export function must<T, E>(result: Result<T, E>): T {
  if (!result.ok) throw new Error(String(result.error));
  return result.value;
}

export function mustError<T, E>(result: Result<T, E>): E {
  if (result.ok) throw new Error("expected a failure");
  return result.error;
}

/** One sealed block with a canonical payload; defaults to the first block of the campaign. */
export function storageBlock(
  payload: string,
  options: {
    readonly sequence?: number;
    readonly previous?: string;
    readonly revision?: number;
    readonly campaign?: VillageCampaignId;
  } = {},
): VillageStorageBlock {
  return must(
    sealVillageStorageBlock({
      campaign: options.campaign ?? STORAGE_CAMPAIGN,
      revision: options.revision ?? 1,
      sequence: options.sequence ?? 0,
      previous: options.previous ?? VILLAGE_STORAGE_ORIGIN,
      payload,
    }),
  );
}

/** Seals a chain of blocks for one revision, linking each block to the previous one. */
export function storageChain(
  payloads: readonly string[],
  options: {
    readonly revision?: number;
    readonly previous?: string;
    readonly campaign?: VillageCampaignId;
  } = {},
): readonly VillageStorageBlock[] {
  const blocks: VillageStorageBlock[] = [];
  let previous = options.previous ?? VILLAGE_STORAGE_ORIGIN;
  payloads.forEach((payload, sequence) => {
    const block = storageBlock(payload, {
      sequence,
      previous,
      revision: options.revision ?? 1,
      campaign: options.campaign ?? STORAGE_CAMPAIGN,
    });
    blocks.push(block);
    previous = block.digest;
  });
  return blocks;
}

/** Confirmed manifest of one revision from its blocks. */
export function storageManifest(
  blocks: readonly VillageStorageBlock[],
  options: {
    readonly previousRevision?: number;
    readonly previousRoot?: string;
    readonly campaign?: VillageCampaignId;
  } = {},
): VillageStorageManifest {
  return must(
    confirmVillageStorageManifest({
      campaign: options.campaign ?? STORAGE_CAMPAIGN,
      previousRevision: options.previousRevision ?? 0,
      previousRoot: options.previousRoot ?? VILLAGE_STORAGE_ORIGIN,
      blocks,
    }),
  );
}

export function storageRequest(
  expectedRevision: number,
  blocks: readonly VillageStorageBlock[],
): VillageStoragePublicationRequest {
  return { expectedRevision, blockDigests: blocks.map((block) => block.digest) };
}

/** Publishes one revision into the index and returns the whole publication. */
export function storagePublish(
  index: VillageStorageIndex,
  blocks: readonly VillageStorageBlock[],
  key = "key-1",
  request?: VillageStoragePublicationRequest,
): VillageStoragePublication {
  const manifest = storageManifest(blocks, {
    previousRevision: index.pointer?.revision ?? 0,
    previousRoot: index.pointer?.root ?? VILLAGE_STORAGE_ORIGIN,
    campaign: STORAGE_CAMPAIGN,
  });
  return must(
    publishVillageStorageRevision({
      index,
      requestKey: key,
      request: request ?? storageRequest(index.pointer?.revision ?? 0, blocks),
      manifest,
    }),
  );
}

export function emptyStorageIndex(): VillageStorageIndex {
  return emptyVillageStorageIndex(STORAGE_CAMPAIGN);
}

/** A copy of a manifest whose first block points to another previous digest. */
export function manifestWithFirstPrevious(
  manifest: VillageStorageManifest,
  previous: string,
): VillageStorageManifest {
  const first = manifest.blocks[0];
  if (first === undefined) throw new Error("the fixture manifest has no block");
  return { ...manifest, blocks: [{ ...first, previous }, ...manifest.blocks.slice(1)] };
}
