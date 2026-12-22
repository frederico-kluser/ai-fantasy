/** Local commands for independent histories inside a single campaign (ARQ-04). */
import {
  canonicalize,
  confirmVillageStorageManifest,
  parseVillageForkCommand,
  publishVillageStorageRevision,
  villageStorageBlockSchema,
  type VillageBranch,
  type VillageCampaignId,
  type VillageStorageBlock,
} from "@ai-fantasy/engine";
import { z } from "zod";

import { createKeyedQueue } from "./keyed-queue.ts";
import {
  campaignPaths,
  createStoreContext,
  putBlock,
  readBlock,
  storeFailure,
  type ReadBlockResult,
  type StoreContext,
} from "./village-block-repository.ts";
import {
  branchContext,
  createArchive,
  loadArchive,
  type BranchResult,
  type Location,
} from "./village-branch-archive.ts";
import {
  writePublication,
  type PublishResult,
  type VillageStorageStoreOptions,
} from "./village-store.ts";

const location = z.strictObject({
  campaign: z
    .int()
    .nonnegative()
    .transform((v) => v as VillageCampaignId),
  branch: z.int().positive(),
});
const appendCommand = location.extend({
  requestKey: z.string().min(1),
  blocks: z.array(villageStorageBlockSchema).min(1),
});
type Append = z.output<typeof appendCommand>;

/** Local API. Every untrusted command is validated before it can name a file. */
export interface VillageBranchStore {
  readonly fork: (raw: unknown) => Promise<BranchResult<VillageBranch>>;
  readonly open: (campaign: unknown, branch: unknown) => Promise<BranchResult<VillageBranch>>;
  readonly append: (raw: unknown) => Promise<BranchResult<PublishResult>>;
  readonly read: (
    campaign: unknown,
    branch: unknown,
    digest: unknown,
  ) => Promise<BranchResult<ReadBlockResult | undefined>>;
}

// Cover multiple instances in the same local server. The campaign repository
// has its own queues and the fork reads only immutable confirmed revisions.
const writes = createKeyedQueue();

function invalid(): BranchResult<never> {
  return { ok: false, error: { code: "INVALID_BRANCH" } };
}

async function write<T>(
  ctx: StoreContext,
  id: Location,
  action: () => Promise<BranchResult<T>>,
): Promise<BranchResult<T>> {
  try {
    const paths = campaignPaths(branchContext(ctx, id), id.campaign);
    return await writes(paths.index, action);
  } catch {
    return { ok: false, error: storeFailure("STORAGE_BUSY") };
  }
}

async function saveBlocks(ctx: StoreContext, input: Append): Promise<BranchResult<undefined>> {
  for (const block of input.blocks) {
    const text = canonicalize(block);
    if (Buffer.byteLength(text) > ctx.maxBlockBytes) {
      return { ok: false, error: { code: "INVALID_STORAGE_BLOCK", field: "blockBytes" } };
    }
    const saved = await putBlock(ctx, input.campaign, block, text);
    if (!saved.ok) return saved;
  }
  return { ok: true, value: undefined };
}

function planAppend(state: VillageBranch, input: Append, first: VillageStorageBlock) {
  const expectedRevision = first.revision - 1;
  const previous = state.index.revisions[expectedRevision - 1];
  if (first.revision <= state.manifest.cut.revision || previous === undefined) return invalid();
  const manifest = confirmVillageStorageManifest({
    campaign: input.campaign,
    previousRevision: expectedRevision,
    previousRoot: previous.root,
    blocks: input.blocks,
  });
  if (!manifest.ok) return manifest;
  const request = { expectedRevision, blockDigests: input.blocks.map((block) => block.digest) };
  const published = publishVillageStorageRevision({
    index: state.index,
    requestKey: input.requestKey,
    request,
    manifest: manifest.value,
  });
  if (!published.ok) return published;
  return { ok: true, value: { manifest: manifest.value, published: published.value } } as const;
}

async function append(ctx: StoreContext, input: Append): Promise<BranchResult<PublishResult>> {
  const archive = await loadArchive(ctx, input);
  if (!archive.ok) return archive;
  const first = input.blocks[0];
  if (first === undefined) return invalid();
  const plan = planAppend(archive.value.state, input, first);
  if (!plan.ok) return plan;
  const { manifest, published } = plan.value;
  if (published.reused) return { ok: true, value: { receipt: published.receipt, reused: true } };
  const stored = await saveBlocks(ctx, input);
  if (!stored.ok) return stored;
  return writePublication(ctx, input.campaign, manifest, published);
}

async function readConfirmed(
  ctx: StoreContext,
  id: Location,
  digest: string,
): Promise<BranchResult<ReadBlockResult | undefined>> {
  const archive = await loadArchive(ctx, id);
  if (!archive.ok) return archive;
  const confirmed = archive.value.chain.some((manifest) =>
    manifest.blocks.some((block) => block.digest === digest),
  );
  if (!confirmed) return { ok: true, value: undefined };
  return readBlock(ctx, id.campaign, digest);
}

/** Create a branch store for a local, single-server data directory. */
export function createVillageBranchStore(
  dataDir: string,
  options: VillageStorageStoreOptions,
): VillageBranchStore {
  const ctx = createStoreContext(dataDir, options);
  return {
    fork: async (raw) => {
      const input = parseVillageForkCommand(raw);
      if (!input.ok) return input;
      return write(ctx, input.value, () => createArchive(ctx, input.value));
    },
    open: async (campaign, branch) => {
      const id = location.safeParse({ campaign, branch });
      if (!id.success) return invalid();
      const archive = await loadArchive(branchContext(ctx, id.data), id.data);
      if (!archive.ok) return archive;
      return { ok: true, value: archive.value.state };
    },
    append: async (raw) => {
      const input = appendCommand.safeParse(raw);
      if (!input.success) return invalid();
      return write(ctx, input.data, () => append(branchContext(ctx, input.data), input.data));
    },
    read: async (campaign, branch, digest) => {
      const id = location.safeParse({ campaign, branch });
      if (!id.success || typeof digest !== "string" || !/^[0-9a-f]{16}$/.test(digest))
        return invalid();
      return readConfirmed(branchContext(ctx, id.data), id.data, digest);
    },
  };
}
