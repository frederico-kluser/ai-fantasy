/** One sealed history block per calendar cut, on the original local ARQ-04 branch. */
import {
  canonicalize,
  confirmVillageStorageManifest,
  err,
  ok,
  parseVillageStorageBlock,
  parseVillageStorageIndex,
  parseVillageStorageManifest,
  type Result,
  type VillageStorageBlock,
  type VillageStorageRevision,
} from "@ai-fantasy/engine";
import { z } from "zod";
import type { VillageIssue } from "./protocol.ts";

type Answer<T> = Result<T, VillageIssue>;

/** The executor publishes only after save returns the exact expected receipt. */
export interface VillageArchivePort {
  readonly save: (block: VillageStorageBlock) => Promise<Answer<true>>;
  readonly read: (campaign: number) => Promise<Answer<VillageStorageBlock>>;
}

const path = (campaign: number) => `/api/village/campaigns/${String(campaign)}`;
const headShape = z.strictObject({
  campaign: z.uint32(),
  pointer: z.unknown(),
  revisions: z.unknown(),
});
const uploadShape = z.object({
  digest: z.string(),
  revision: z.int(),
  sequence: z.literal(0),
  previous: z.string(),
});

async function exchange(url: string, init: RequestInit = {}): Promise<Answer<unknown>> {
  try {
    const response = await fetch(url, {
      cache: "no-store",
      signal: AbortSignal.timeout(15000),
      ...init,
    });
    if (response.status === 404) return err("NOT_FOUND");
    if (response.status === 409) return err("CONFLICT");
    if (!response.ok) return err("OFFLINE");
    const value: unknown = await response.json();
    return ok(value);
  } catch {
    return err("OFFLINE");
  }
}

function revisionOf(block: VillageStorageBlock) {
  const { campaign, revision, previous } = block;
  const result = confirmVillageStorageManifest({
    campaign,
    previousRevision: revision - 1,
    previousRoot: previous,
    blocks: [block],
  });
  return result.ok ? result.value : null;
}

function checkReceipt(raw: unknown, block: VillageStorageBlock): Answer<true> {
  const manifest = revisionOf(block);
  const ref = manifest?.blocks[0];
  if (!manifest || !ref) return err("DAMAGED");
  const receipt = z.strictObject({
    formatVersion: z.literal(1),
    storageClass: z.literal("HISTORY"),
    campaign: z.literal(block.campaign),
    revision: z.literal(block.revision),
    expectedRevision: z.literal(block.revision - 1),
    root: z.literal(block.digest),
    manifest: z.literal(manifest.confirmation),
    blockCount: z.literal(1),
    payloadBytes: z.literal(block.payloadBytes),
    blockBytes: z.literal(ref.blockBytes),
  });
  return receipt.safeParse(raw).success ? ok(true) : err("DAMAGED");
}

async function save(block: VillageStorageBlock): Promise<Answer<true>> {
  const root = path(block.campaign);
  const headers = { "Content-Type": "application/json" };
  const sent = await exchange(`${root}/blocks/${block.digest}`, {
    method: "PUT",
    headers,
    body: canonicalize(block),
  });
  if (!sent.ok) return sent;
  const receipt = uploadShape.safeParse(sent.value);
  if (
    !receipt.success ||
    receipt.data.digest !== block.digest ||
    receipt.data.revision !== block.revision ||
    receipt.data.previous !== block.previous
  )
    return err("DAMAGED");
  const stored = await exchange(`${root}/revisions`, {
    method: "POST",
    headers: { ...headers, "Idempotency-Key": `observ-1-${block.digest}` },
    body: JSON.stringify({ expectedRevision: block.revision - 1, blocks: [block.digest] }),
  });
  return stored.ok ? checkReceipt(stored.value, block) : stored;
}

function history(raw: unknown, campaign: number): readonly VillageStorageRevision[] | null {
  const head = headShape.safeParse(raw);
  if (!head.success || head.data.campaign !== campaign) return null;
  const full = parseVillageStorageIndex({ ...head.data, formatVersion: 1, receipts: [] });
  if (!full.ok || !full.value.pointer) return null;
  return full.value.revisions;
}

function matches(block: VillageStorageBlock, row: VillageStorageRevision): boolean {
  const manifest = revisionOf(block);
  return (
    block.digest === row.root &&
    block.revision === row.revision &&
    block.previous === row.previousRoot &&
    row.blockCount === 1 &&
    block.payloadBytes === row.payloadBytes &&
    manifest?.confirmation === row.manifest &&
    manifest.blocks[0]?.blockBytes === row.blockBytes
  );
}

async function verifyChain(
  block: VillageStorageBlock,
  rows: readonly VillageStorageRevision[],
): Promise<Answer<VillageStorageBlock>> {
  const raw = await exchange(`${path(block.campaign)}/revisions/${String(block.revision)}`);
  if (!raw.ok) return raw;
  const chain = z
    .strictObject({
      campaign: z.literal(block.campaign),
      revision: z.literal(block.revision),
      root: z.literal(block.digest),
      manifests: z.array(z.unknown()).length(rows.length),
    })
    .safeParse(raw.value);
  if (!chain.success) return err("DAMAGED");
  const matches = chain.data.manifests.every((item, i) => {
    const manifest = parseVillageStorageManifest(item);
    return manifest.ok && manifest.value.confirmation === rows[i]?.manifest;
  });
  return matches ? ok(block) : err("DAMAGED");
}

async function read(campaign: number): Promise<Answer<VillageStorageBlock>> {
  const head = await exchange(path(campaign));
  if (!head.ok) return head;
  const rows = history(head.value, campaign);
  const row = rows?.at(-1);
  if (!rows || !row) return err("DAMAGED");
  const raw = await exchange(`${path(campaign)}/blocks/${row.root}`);
  if (!raw.ok) return raw;
  const block = parseVillageStorageBlock(raw.value);
  if (!block.ok || block.value.campaign !== campaign || !matches(block.value, row))
    return err("DAMAGED");
  return verifyChain(block.value, rows);
}

/** Same-origin routes only. The worker may use this adapter without a model key. */
export const villageArchive: VillageArchivePort = { save, read };
