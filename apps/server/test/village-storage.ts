/**
 * Shared helpers of the ARQ-03 server tests: canonical blocks, their gzip
 * transport, publication requests and the local HTTP calls of the village
 * storage routes.
 */
import { readFileSync } from "node:fs";
import { rename } from "node:fs/promises";
import { join } from "node:path";
import { gzipSync } from "node:zlib";

import {
  canonicalize,
  sealVillageStorageBlock,
  VILLAGE_STORAGE_ORIGIN,
  type VillageStorageBlock,
  type VillageStorageManifest,
  type VillageStorageReceipt,
} from "@ai-fantasy/engine";
import type { FastifyInstance } from "fastify";

import { NODE_IO, type AtomicWriteIo } from "../src/atomic-write.ts";
import { fileError, LOCAL_HOST } from "./support.ts";

export const STORAGE_CAMPAIGN = 7;
export const STORAGE_CAMPAIGN_PATH = "7";

export interface ChainOptions {
  readonly revision?: number;
  readonly previous?: string;
  readonly campaign?: number;
}

/** One sealed block; `previous` defaults to the storage origin. */
export function storageBlock(
  payload: string,
  options: ChainOptions & { readonly sequence?: number } = {},
): VillageStorageBlock {
  const result = sealVillageStorageBlock({
    campaign: (options.campaign ?? STORAGE_CAMPAIGN) as VillageStorageBlock["campaign"],
    revision: options.revision ?? 1,
    sequence: options.sequence ?? 0,
    previous: options.previous ?? VILLAGE_STORAGE_ORIGIN,
    payload,
  });
  if (!result.ok) throw new Error(`invalid test block: ${result.error.code}`);
  return result.value;
}

/** A chain of sealed blocks for one revision. */
export function storageChain(
  payloads: readonly string[],
  options: ChainOptions = {},
): readonly VillageStorageBlock[] {
  const blocks: VillageStorageBlock[] = [];
  let previous = options.previous ?? VILLAGE_STORAGE_ORIGIN;
  payloads.forEach((payload, sequence) => {
    const block = storageBlock(payload, {
      ...options,
      sequence,
      previous,
    });
    blocks.push(block);
    previous = block.digest;
  });
  return blocks;
}

export function blockText(block: VillageStorageBlock): string {
  return canonicalize(block);
}

export function chainRoot(blocks: readonly VillageStorageBlock[]): string {
  const last = blocks[blocks.length - 1];
  if (last === undefined) throw new Error("the fixture chain has no block");
  return last.digest;
}

export function blockAt(
  blocks: readonly VillageStorageBlock[],
  index: number,
): VillageStorageBlock {
  const block = blocks[index];
  if (block === undefined) throw new Error("the fixture chain has no such block");
  return block;
}

export function gzipText(text: string): Buffer {
  return gzipSync(Buffer.from(text, "utf8"));
}

/** An atomic file layer whose index rename always reports a busy file. */
export function indexBusyIo(): AtomicWriteIo {
  return {
    ...NODE_IO,
    wait: async () => {
      await Promise.resolve();
    },
    rename: async (from, to) => {
      if (to.endsWith("index.json")) throw fileError("EPERM");
      await rename(from, to);
    },
  };
}

export function mustOk<T>(
  result:
    | {
        readonly ok: true;
        readonly value: T;
      }
    | { readonly ok: false; readonly error: unknown },
): T {
  if (!result.ok) throw new Error(`unexpected failure: ${JSON.stringify(result.error)}`);
  return result.value;
}

export function blockFile(dataDir: string, campaign: string, digest: string): string {
  return join(dataDir, "village", "campaigns", campaign, "blocks", `${digest}.json.gz`);
}

export function readBlockFile(dataDir: string, campaign: string, digest: string): Buffer {
  return readFileSync(blockFile(dataDir, campaign, digest));
}

function localHeaders(extra: Record<string, string> = {}): Record<string, string> {
  return { host: LOCAL_HOST, ...extra };
}

export async function uploadBlock(
  app: FastifyInstance,
  block: VillageStorageBlock,
  body: Buffer | string,
  contentType = "application/gzip",
  campaign = STORAGE_CAMPAIGN_PATH,
) {
  return app.inject({
    method: "PUT",
    url: `/api/village/campaigns/${campaign}/blocks/${block.digest}`,
    headers: localHeaders({ "content-type": contentType }),
    payload: body,
  });
}

export async function uploadCompressed(
  app: FastifyInstance,
  block: VillageStorageBlock,
  campaign = STORAGE_CAMPAIGN_PATH,
) {
  return uploadBlock(app, block, gzipText(blockText(block)), "application/gzip", campaign);
}

export async function uploadChain(
  app: FastifyInstance,
  blocks: readonly VillageStorageBlock[],
  campaign = STORAGE_CAMPAIGN_PATH,
): Promise<void> {
  for (const block of blocks) {
    const response = await uploadCompressed(app, block, campaign);
    if (response.statusCode !== 200) {
      throw new Error(`test block upload failed with ${String(response.statusCode)}`);
    }
  }
}

export async function publish(
  app: FastifyInstance,
  blocks: readonly VillageStorageBlock[],
  options: {
    readonly key?: string;
    readonly expectedRevision?: number;
    readonly campaign?: string;
    readonly digests?: readonly string[];
  } = {},
) {
  return app.inject({
    method: "POST",
    url: `/api/village/campaigns/${options.campaign ?? STORAGE_CAMPAIGN_PATH}/revisions`,
    headers: localHeaders({
      "content-type": "application/json",
      "idempotency-key": options.key ?? "publish-key-1",
    }),
    payload: {
      expectedRevision: options.expectedRevision ?? 0,
      blocks: options.digests ?? blocks.map((block) => block.digest),
    },
  });
}

export async function readHead(app: FastifyInstance, campaign = STORAGE_CAMPAIGN_PATH) {
  return app.inject({
    url: `/api/village/campaigns/${campaign}`,
    headers: localHeaders(),
  });
}

export async function readRevision(
  app: FastifyInstance,
  revision: number,
  campaign = STORAGE_CAMPAIGN_PATH,
) {
  return app.inject({
    url: `/api/village/campaigns/${campaign}/revisions/${String(revision)}`,
    headers: localHeaders(),
  });
}

export async function readBlock(
  app: FastifyInstance,
  digest: string,
  campaign = STORAGE_CAMPAIGN_PATH,
) {
  return app.inject({
    url: `/api/village/campaigns/${campaign}/blocks/${digest}`,
    headers: localHeaders(),
  });
}

export function receiptOf(response: { json: () => unknown }): VillageStorageReceipt {
  return response.json() as VillageStorageReceipt;
}

export function manifestsOf(response: { json: () => unknown }): readonly VillageStorageManifest[] {
  const body = response.json() as { manifests?: VillageStorageManifest[] };
  return body.manifests ?? [];
}
