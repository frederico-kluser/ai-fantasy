/**
 * Reproducible size evidence for the ARQ-03 chunked village storage. It runs a
 * local server in memory over a temporary data folder, uploads compressed
 * canonical blocks with repetitive and variable payloads, publishes one
 * revision per scenario and measures request bytes, uncompressed bytes and
 * stored bytes. The default run also checks a payload above 32 MiB in total and
 * one oversized single request. No network, key, clock or model is used.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { gzipSync } from "node:zlib";

import {
  canonicalize,
  sealVillageStorageBlock,
  VILLAGE_STORAGE_ORIGIN,
  type VillageCampaignId,
  type VillageStorageBlock,
} from "@ai-fantasy/engine";
import type { FastifyInstance } from "fastify";

import { loadConfig } from "../../apps/server/src/config.ts";
import { buildApp } from "../../apps/server/src/server.ts";

/** Default server body limit (32 MiB). */
export const STORAGE_SESSION_LIMIT = 33_554_432;
const HOST = "127.0.0.1:4318";

/** Sizes of the reproducible evidence run; tests shrink them. */
export interface StorageEvidenceOptions {
  readonly smallBlocks?: number;
  readonly smallPayloadBytes?: number;
  readonly largeBlocks?: number;
  readonly largePayloadBytes?: number;
  readonly sessionLimitBytes?: number;
}

/** One measured upload or publication row. */
export interface StorageScenarioRow {
  readonly name: string;
  readonly blocks: number;
  readonly payloadBytes: number;
  readonly uncompressedBytes: number;
  readonly requestBytes: number;
  readonly storedBytes: number;
  readonly publishStatus: number;
}

/** Result of the evidence run. */
export interface StorageEvidenceReport {
  readonly sessionLimitBytes: number;
  readonly scenarios: readonly StorageScenarioRow[];
  readonly oversizedSingle: {
    readonly bytes: number;
    readonly status: number;
    readonly code: string | null;
  };
}

interface SizeAnswer {
  readonly requestBytes: number;
  readonly uncompressedBytes: number;
  readonly payloadBytes: number;
  readonly storedBytes: number;
}

interface PayloadSpec {
  readonly name: string;
  readonly payloads: readonly string[];
}

function variablePayload(bytes: number, seed: number): string {
  const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
  let state = seed >>> 0;
  let text = "";
  for (let index = 0; index < bytes; index += 1) {
    state = (Math.imul(state, 1_664_525) + 1_013_904_223) >>> 0;
    text += alphabet.charAt(state >>> 26);
  }
  return text;
}

function payloadSpecs(options: StorageEvidenceOptions): readonly PayloadSpec[] {
  const smallBlocks = options.smallBlocks ?? 4;
  const smallBytes = options.smallPayloadBytes ?? 524_288;
  const largeBlocks = options.largeBlocks ?? 3;
  const largeBytes = options.largePayloadBytes ?? 11_534_336;
  const repetitive = Array.from({ length: smallBlocks }, () => "x".repeat(smallBytes));
  const variable = Array.from({ length: smallBlocks }, (_unused, index) =>
    variablePayload(smallBytes, 101 + index),
  );
  const large = Array.from({ length: largeBlocks }, () => "y".repeat(largeBytes));
  return [
    { name: "repetitive", payloads: repetitive },
    { name: "variable", payloads: variable },
    { name: "large-repetitive", payloads: large },
  ];
}

function sealChain(payloads: readonly string[], campaign: number): readonly VillageStorageBlock[] {
  let previous = VILLAGE_STORAGE_ORIGIN;
  return payloads.map((payload, sequence) => {
    const sealed = sealVillageStorageBlock({
      campaign: campaign as VillageCampaignId,
      revision: 1,
      sequence,
      previous,
      payload,
    });
    if (!sealed.ok) throw new Error(`invalid evidence block: ${sealed.error.code}`);
    previous = sealed.value.digest;
    return sealed.value;
  });
}

async function uploadBlock(
  app: FastifyInstance,
  campaign: number,
  block: VillageStorageBlock,
): Promise<SizeAnswer> {
  const body = gzipSync(Buffer.from(canonicalize(block), "utf8"));
  const response = await app.inject({
    method: "PUT",
    url: `/api/village/campaigns/${String(campaign)}/blocks/${block.digest}`,
    headers: { host: HOST, "content-type": "application/gzip" },
    payload: body,
  });
  if (response.statusCode !== 200) {
    throw new Error(`evidence upload failed with ${String(response.statusCode)}`);
  }
  return response.json<SizeAnswer>();
}

async function publishBlocks(
  app: FastifyInstance,
  campaign: number,
  blocks: readonly VillageStorageBlock[],
): Promise<number> {
  const response = await app.inject({
    method: "POST",
    url: `/api/village/campaigns/${String(campaign)}/revisions`,
    headers: {
      host: HOST,
      "content-type": "application/json",
      "idempotency-key": `evidence-${String(campaign)}`,
    },
    payload: { expectedRevision: 0, blocks: blocks.map((block) => block.digest) },
  });
  return response.statusCode;
}

async function measureScenario(
  app: FastifyInstance,
  campaign: number,
  spec: PayloadSpec,
): Promise<StorageScenarioRow> {
  const blocks = sealChain(spec.payloads, campaign);
  let requestBytes = 0;
  let uncompressedBytes = 0;
  let payloadBytes = 0;
  let storedBytes = 0;
  for (const block of blocks) {
    const size = await uploadBlock(app, campaign, block);
    requestBytes += size.requestBytes;
    uncompressedBytes += size.uncompressedBytes;
    payloadBytes += size.payloadBytes;
    storedBytes += size.storedBytes;
  }
  const publishStatus = await publishBlocks(app, campaign, blocks);
  return {
    name: spec.name,
    blocks: blocks.length,
    payloadBytes,
    uncompressedBytes,
    requestBytes,
    storedBytes,
    publishStatus,
  };
}

async function oversizedSingle(app: FastifyInstance, sessionLimitBytes: number) {
  const bytes = sessionLimitBytes + 1;
  const response = await app.inject({
    method: "PUT",
    url: "/api/village/campaigns/9/blocks/0000000000000000",
    headers: { host: HOST, "content-type": "application/json" },
    payload: Buffer.alloc(bytes, 0x78),
  });
  const body = response.json<{ error?: { code?: string } }>();
  return { bytes, status: response.statusCode, code: body.error?.code ?? null };
}

/**
 * Runs the evidence scenarios on a temporary local server and returns the
 * measured rows. The optional sizes exist only for the fast unit test.
 */
export async function buildStorageEvidence(
  options: StorageEvidenceOptions = {},
): Promise<StorageEvidenceReport> {
  const sessionLimitBytes = options.sessionLimitBytes ?? STORAGE_SESSION_LIMIT;
  const dataDir = mkdtempSync(join(tmpdir(), "ai-fantasy-storage-evidence-"));
  const config = loadConfig(
    {
      DATA_DIR: dataDir,
      SESSION_BODY_LIMIT_BYTES: String(sessionLimitBytes),
      LOG_LEVEL: "silent",
    },
    dataDir,
  );
  if (!config.ok) {
    rmSync(dataDir, { recursive: true, force: true });
    throw new Error(config.error);
  }
  const app = buildApp({ config: config.value, webDistDir: join(dataDir, "web") });
  try {
    const scenarios: StorageScenarioRow[] = [];
    for (const [index, spec] of payloadSpecs(options).entries()) {
      scenarios.push(await measureScenario(app, index + 1, spec));
    }
    return {
      sessionLimitBytes,
      scenarios,
      oversizedSingle: await oversizedSingle(app, sessionLimitBytes),
    };
  } finally {
    await app.close();
    rmSync(dataDir, { recursive: true, force: true });
  }
}

/* v8 ignore start -- @preserve: process entry point exercised by the evidence command */
if (import.meta.main) {
  const report = await buildStorageEvidence();
  console.log(JSON.stringify(report, null, 2));
  process.exitCode = report.oversizedSingle.status === 413 ? 0 : 1;
}
/* v8 ignore stop -- @preserve */
