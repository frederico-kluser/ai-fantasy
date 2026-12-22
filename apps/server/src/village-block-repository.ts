/**
 * Low-level durable block repository of the village storage (ARQ-03): paths,
 * compressed immutable blocks, manifest files and the parsed atomic index.
 * Every read validates its document before returning it; a missing or corrupt
 * file becomes a typed value, never partial data.
 */
import { readFile } from "node:fs/promises";
import { gunzipSync, gzipSync } from "node:zlib";

import {
  canonicalize,
  checkVillageStorageBlock,
  checkVillageStorageRevision,
  emptyVillageStorageIndex,
  parseVillageStorageBlock,
  parseVillageStorageIndex,
  parseVillageStorageManifest,
  type VillageCampaignId,
  type VillageStorageBlock,
  type VillageStorageError,
  type VillageStorageIndex,
  type VillageStorageManifest,
} from "@ai-fantasy/engine";

import { NODE_IO, writeFileAtomically, type AtomicWriteIo } from "./atomic-write.ts";
import { unlessMissing } from "./fs-errors.ts";
import { createKeyedQueue, type KeyedQueue } from "./keyed-queue.ts";
import { resolveInside } from "./session-store.ts";
import type { Result } from "./result.ts";

/** Failure of the repository: an engine conflict or a Node I/O outcome. */
export type VillageStoreError =
  | VillageStorageError
  | { readonly code: "STORAGE_BUSY" }
  | { readonly code: "STORAGE_CORRUPT" }
  | { readonly code: "STORAGE_NOT_FOUND" };

/** What storing one block found. */
export interface StoredBlockResult {
  readonly duplicate: boolean;
  readonly storedBytes: number;
}

/** A block read from disk with its stored size. */
export interface ReadBlockResult {
  readonly block: VillageStorageBlock;
  readonly storedBytes: number;
}

/** Options of the low-level repository. */
export interface StoreOptions {
  readonly maxBlockBytes: number;
  readonly io?: AtomicWriteIo;
}

/** Shared queues, limits and paths of one repository instance. */
export interface StoreContext {
  /** Optional private root of a validated village branch or staging directory. */
  readonly archiveDir?: string;
  readonly dataDir: string;
  readonly maxBlockBytes: number;
  readonly io: AtomicWriteIo;
  readonly fileQueue: KeyedQueue;
  readonly campaignQueue: KeyedQueue;
}

/** The files of one campaign. */
export interface CampaignPaths {
  readonly index: string;
  readonly manifest: (revision: number) => string;
  readonly block: (digest: string) => string;
}

export function createStoreContext(dataDir: string, options: StoreOptions): StoreContext {
  return {
    dataDir,
    maxBlockBytes: options.maxBlockBytes,
    io: options.io ?? NODE_IO,
    fileQueue: createKeyedQueue(),
    campaignQueue: createKeyedQueue(),
  };
}

export function storeFailure(
  code: "STORAGE_BUSY" | "STORAGE_CORRUPT" | "STORAGE_NOT_FOUND",
): VillageStoreError {
  return { code };
}

export function campaignPaths(ctx: StoreContext, campaign: VillageCampaignId): CampaignPaths {
  const root =
    ctx.archiveDir ?? resolveInside(ctx.dataDir, ["village", "campaigns", String(campaign)]);
  return {
    index: resolveInside(root, ["index.json"]),
    manifest: (revision) => resolveInside(root, ["revisions", `${String(revision)}.manifest.json`]),
    block: (digest) => resolveInside(root, ["blocks", `${digest}.json.gz`]),
  };
}

function decodeBlock(bytes: Buffer, maxBlockBytes: number): string | undefined {
  try {
    return gunzipSync(bytes, { maxOutputLength: maxBlockBytes }).toString("utf8");
  } catch {
    return undefined;
  }
}

function parseStoredBlock(text: string): VillageStorageBlock | undefined {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    return undefined;
  }
  const parsed = parseVillageStorageBlock(raw);
  return parsed.ok ? parsed.value : undefined;
}

export async function readText(ctx: StoreContext, file: string): Promise<string | undefined> {
  const bytes = await ctx.fileQueue(file, () => unlessMissing(readFile(file), undefined));
  return bytes?.toString("utf8");
}

export async function writeText(ctx: StoreContext, file: string, text: string) {
  return ctx.fileQueue(file, () => writeFileAtomically(file, text, ctx.io));
}

function parseIndexText(
  campaign: VillageCampaignId,
  text: string,
): Result<VillageStorageIndex, VillageStoreError> {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    return { ok: false, error: storeFailure("STORAGE_CORRUPT") };
  }
  const parsed = parseVillageStorageIndex(raw);
  if (!parsed.ok || parsed.value.campaign !== campaign) {
    return { ok: false, error: storeFailure("STORAGE_CORRUPT") };
  }
  return parsed;
}

export async function readIndex(
  ctx: StoreContext,
  campaign: VillageCampaignId,
): Promise<Result<VillageStorageIndex, VillageStoreError>> {
  let text: string | undefined;
  try {
    text = await readText(ctx, campaignPaths(ctx, campaign).index);
  } catch {
    return { ok: false, error: storeFailure("STORAGE_CORRUPT") };
  }
  return text === undefined
    ? { ok: true, value: emptyVillageStorageIndex(campaign) }
    : parseIndexText(campaign, text);
}

export async function readManifest(
  ctx: StoreContext,
  campaign: VillageCampaignId,
  revision: number,
): Promise<Result<VillageStorageManifest | undefined, VillageStoreError>> {
  let text: string | undefined;
  try {
    text = await readText(ctx, campaignPaths(ctx, campaign).manifest(revision));
  } catch {
    return { ok: false, error: storeFailure("STORAGE_CORRUPT") };
  }
  if (text === undefined) return { ok: true, value: undefined };
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    return { ok: false, error: storeFailure("STORAGE_CORRUPT") };
  }
  const parsed = parseVillageStorageManifest(raw);
  if (!parsed.ok) return { ok: false, error: storeFailure("STORAGE_CORRUPT") };
  return { ok: true, value: parsed.value };
}

export async function readBlock(
  ctx: StoreContext,
  campaign: VillageCampaignId,
  digest: string,
): Promise<Result<ReadBlockResult | undefined, VillageStoreError>> {
  const file = campaignPaths(ctx, campaign).block(digest);
  let bytes: Buffer | undefined;
  try {
    bytes = await ctx.fileQueue(file, () => unlessMissing(readFile(file), undefined));
  } catch {
    return { ok: false, error: storeFailure("STORAGE_CORRUPT") };
  }
  if (bytes === undefined) return { ok: true, value: undefined };
  const text = decodeBlock(bytes, ctx.maxBlockBytes);
  if (text === undefined) return { ok: false, error: storeFailure("STORAGE_CORRUPT") };
  const block = parseStoredBlock(text);
  const matches =
    block !== undefined &&
    block.digest === digest &&
    block.campaign === campaign &&
    canonicalize(block) === text;
  if (!matches) return { ok: false, error: storeFailure("STORAGE_CORRUPT") };
  return { ok: true, value: { block, storedBytes: bytes.length } };
}

export async function putBlock(
  ctx: StoreContext,
  campaign: VillageCampaignId,
  block: VillageStorageBlock,
  text: string,
): Promise<Result<StoredBlockResult, VillageStoreError>> {
  const checked = checkVillageStorageBlock(block);
  if (!checked.ok) return checked;
  const compressed = gzipSync(Buffer.from(text, "utf8"));
  const file = campaignPaths(ctx, campaign).block(block.digest);
  return ctx.fileQueue(file, async () => {
    let existing: Buffer | undefined;
    try {
      existing = await unlessMissing(readFile(file), undefined);
    } catch {
      existing = undefined;
    }
    if (existing !== undefined && decodeBlock(existing, ctx.maxBlockBytes) === text) {
      return { ok: true, value: { duplicate: true, storedBytes: existing.length } };
    }
    const written = await writeFileAtomically(file, compressed, ctx.io);
    if (!written.ok) return { ok: false, error: storeFailure("STORAGE_BUSY") };
    return {
      ok: true,
      value: { duplicate: existing !== undefined, storedBytes: compressed.length },
    };
  });
}

export function summaryMatchesManifest(
  summary: VillageStorageIndex["revisions"][number],
  manifest: VillageStorageManifest,
  campaign: VillageCampaignId,
): boolean {
  const payloadBytes = manifest.blocks.reduce((sum, block) => sum + block.payloadBytes, 0);
  const blockBytes = manifest.blocks.reduce((sum, block) => sum + block.blockBytes, 0);
  const fields = [
    manifest.campaign === campaign,
    manifest.revision === summary.revision,
    manifest.previousRevision === summary.previousRevision,
    manifest.previousRoot === summary.previousRoot,
    manifest.root === summary.root,
    manifest.confirmation === summary.manifest,
    manifest.blocks.length === summary.blockCount,
    payloadBytes === summary.payloadBytes,
    blockBytes === summary.blockBytes,
  ];
  return fields.every(Boolean);
}

export async function readBlocksFor(
  ctx: StoreContext,
  campaign: VillageCampaignId,
  manifest: VillageStorageManifest,
): Promise<Result<readonly VillageStorageBlock[], VillageStoreError>> {
  const blocks: VillageStorageBlock[] = [];
  for (const ref of manifest.blocks) {
    const read = await readBlock(ctx, campaign, ref.digest);
    if (!read.ok) return read;
    if (read.value === undefined) {
      return {
        ok: false,
        error: {
          code: "BLOCK_MISSING",
          field: "blocks",
          block: ref.sequence,
          digest: ref.digest,
          revision: manifest.revision,
        },
      };
    }
    blocks.push(read.value.block);
  }
  return { ok: true, value: blocks };
}

async function manifestForSummary(
  ctx: StoreContext,
  campaign: VillageCampaignId,
  summary: VillageStorageIndex["revisions"][number],
): Promise<Result<VillageStorageManifest, VillageStoreError>> {
  const manifest = await readManifest(ctx, campaign, summary.revision);
  if (!manifest.ok) return manifest;
  if (manifest.value === undefined || !summaryMatchesManifest(summary, manifest.value, campaign)) {
    return { ok: false, error: storeFailure("STORAGE_CORRUPT") };
  }
  const blocks = await readBlocksFor(ctx, campaign, manifest.value);
  if (!blocks.ok) return blocks;
  const checked = checkVillageStorageRevision(manifest.value, blocks.value);
  if (!checked.ok) return { ok: false, error: checked.error };
  return { ok: true, value: manifest.value };
}

export async function readRevisionChain(
  ctx: StoreContext,
  campaign: VillageCampaignId,
  revision: number,
): Promise<Result<readonly VillageStorageManifest[], VillageStoreError>> {
  const index = await readIndex(ctx, campaign);
  if (!index.ok) return index;
  if (!index.value.revisions.some((item) => item.revision === revision)) {
    return { ok: false, error: storeFailure("STORAGE_NOT_FOUND") };
  }
  const manifests: VillageStorageManifest[] = [];
  for (const summary of index.value.revisions.slice(0, revision)) {
    const manifest = await manifestForSummary(ctx, campaign, summary);
    if (!manifest.ok) return manifest;
    manifests.push(manifest.value);
  }
  return { ok: true, value: manifests };
}
