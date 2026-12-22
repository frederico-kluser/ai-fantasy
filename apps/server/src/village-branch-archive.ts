/**
 * Atomic installation and verification of an independent branch (ARQ-04).
 * A reflink is optional. Plain copies have the same isolation, including
 * after a file in the source is corrupted or the parent goes offline.
 */
import { constants } from "node:fs";
import { copyFile, mkdir, mkdtemp, rename, rm } from "node:fs/promises";
import { dirname, join } from "node:path";

import {
  canonicalize,
  checkVillageBranchCut,
  forkVillageHistory,
  parseVillageBranch,
  type VillageBranch,
  type VillageBranchError,
  type VillageCampaignId,
  type VillageForkCommand,
  type VillageStorageManifest,
} from "@ai-fantasy/engine";

import type { Result } from "./result.ts";
import { resolveInside } from "./session-store.ts";
import {
  campaignPaths,
  readIndex,
  readRevisionChain,
  readText,
  storeFailure,
  writeText,
  type StoreContext,
  type VillageStoreError,
} from "./village-block-repository.ts";

export type BranchFailure =
  VillageBranchError | VillageStoreError | { readonly code: "BRANCH_EXISTS" };
export type BranchResult<T> = Result<T, BranchFailure>;
export interface Location {
  readonly campaign: VillageCampaignId;
  readonly branch: number;
}
interface Archive {
  readonly state: VillageBranch;
  readonly chain: readonly VillageStorageManifest[];
}

function directory(ctx: StoreContext, id: Location): string {
  return resolveInside(ctx.dataDir, [
    "village",
    "campaigns",
    String(id.campaign),
    "branches",
    String(id.branch),
  ]);
}

/** Bind all paths to one validated identity while retaining the repository queues. */
export function branchContext(ctx: StoreContext, id: Location): StoreContext {
  return { ...ctx, archiveDir: directory(ctx, id) };
}

function corrupt(): BranchResult<never> {
  return { ok: false, error: storeFailure("STORAGE_CORRUPT") };
}

async function readOrigin(ctx: StoreContext, id: Location) {
  const root = dirname(campaignPaths(ctx, id.campaign).index);
  const text = await readText(ctx, join(root, "origin.json"));
  if (text === undefined) return { ok: false, error: { code: "STORAGE_NOT_FOUND" } } as const;
  const raw: unknown = JSON.parse(text);
  const parsed = parseVillageBranch(raw);
  if (!parsed.ok || parsed.value.campaign !== id.campaign || parsed.value.branch !== id.branch) {
    return corrupt();
  }
  return parsed;
}

/** A saved origin alone is insufficient. Verify the pinned cut and each confirmed block. */
export async function loadArchive(ctx: StoreContext, id: Location): Promise<BranchResult<Archive>> {
  try {
    const origin = await readOrigin(ctx, id);
    if (!origin.ok) return origin;
    const index = await readIndex(ctx, id.campaign);
    if (!index.ok) return index;
    const cut = checkVillageBranchCut(index.value, origin.value);
    if (!cut.ok) return cut;
    const chain = await readRevisionChain(ctx, id.campaign, index.value.revisions.length);
    if (!chain.ok) return chain;
    const state = { manifest: origin.value, index: index.value };
    return { ok: true, value: { state, chain: chain.value } };
  } catch {
    return corrupt();
  }
}

async function clonePrefix(
  source: StoreContext,
  target: StoreContext,
  state: VillageBranch,
  chain: readonly VillageStorageManifest[],
): Promise<BranchResult<Archive>> {
  const { campaign } = state.manifest;
  const from = campaignPaths(source, campaign);
  const to = campaignPaths(target, campaign);
  const root = dirname(to.index);
  await mkdir(join(root, "blocks"));
  await mkdir(join(root, "revisions"));
  const flags = constants.COPYFILE_EXCL | constants.COPYFILE_FICLONE;
  for (const revision of chain) {
    await copyFile(from.manifest(revision.revision), to.manifest(revision.revision), flags);
    for (const block of revision.blocks) {
      await copyFile(from.block(block.digest), to.block(block.digest), flags);
    }
  }
  const origin = await writeText(target, join(root, "origin.json"), canonicalize(state.manifest));
  if (!origin.ok) return { ok: false, error: storeFailure("STORAGE_BUSY") };
  const index = await writeText(target, to.index, canonicalize(state.index));
  if (!index.ok) return { ok: false, error: storeFailure("STORAGE_BUSY") };
  return loadArchive(target, state.manifest);
}

async function install(
  source: StoreContext,
  state: VillageBranch,
  chain: readonly VillageStorageManifest[],
): Promise<BranchResult<VillageBranch>> {
  const target = directory(source, state.manifest);
  const parent = dirname(target);
  await mkdir(parent, { recursive: true });
  const stage = await mkdtemp(join(parent, ".fork-"));
  let installed = false;
  try {
    const copy = await clonePrefix(source, { ...source, archiveDir: stage }, state, chain);
    if (!copy.ok) return copy;
    await rename(stage, target);
    installed = true;
    return { ok: true, value: copy.value.state };
  } finally {
    if (!installed) await rm(stage, { recursive: true, force: true });
  }
}

async function forkSource(
  ctx: StoreContext,
  input: VillageForkCommand,
): Promise<BranchResult<StoreContext>> {
  if (input.ancestor === 0) return { ok: true, value: ctx };
  const id = { campaign: input.campaign, branch: input.ancestor };
  const source = branchContext(ctx, id);
  const parent = await loadArchive(source, id);
  if (!parent.ok) return parent;
  if (input.cut.revision < parent.value.state.manifest.cut.revision) {
    return { ok: false, error: { code: "BRANCH_CUT_MISMATCH" } };
  }
  return { ok: true, value: source };
}

/** Repeat the same fork without rolling back the branch. Never replace a competing origin. */
export async function createArchive(
  ctx: StoreContext,
  input: VillageForkCommand,
): Promise<BranchResult<VillageBranch>> {
  const current = await loadArchive(branchContext(ctx, input), input);
  if (current.ok) {
    const { state } = current.value;
    const same = forkVillageHistory(state.index, input);
    if (!same.ok || same.value.manifest.confirmation !== state.manifest.confirmation) {
      return { ok: false, error: { code: "BRANCH_EXISTS" } };
    }
    return { ok: true, value: state };
  }
  if (current.error.code !== "STORAGE_NOT_FOUND") return current;
  const source = await forkSource(ctx, input);
  if (!source.ok) return source;
  const index = await readIndex(source.value, input.campaign);
  if (!index.ok) return index;
  const fork = forkVillageHistory(index.value, input);
  if (!fork.ok) return fork;
  const chain = await readRevisionChain(source.value, input.campaign, input.cut.revision);
  if (!chain.ok) return chain;
  return install(source.value, fork.value, chain.value);
}
