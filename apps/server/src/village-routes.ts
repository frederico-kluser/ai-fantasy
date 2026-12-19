/**
 * Local chunked village storage routes (overview §5, R05/R16, ARQ-03), under
 * `/api/village`:
 *
 * - `PUT /campaigns/:campaignId/blocks/:digest` receives one canonical block,
 *   JSON or gzip, verifies its digest and both size limits and stores it;
 * - `POST /campaigns/:campaignId/revisions` confirms a revision with
 *   `expectedRevision` and the ordered block digests, using `Idempotency-Key`;
 * - `GET /campaigns/:campaignId` returns the pointer and revision summaries;
 * - `GET /campaigns/:campaignId/revisions/:revision` verifies and returns the
 *   complete manifest chain up to that revision;
 * - `GET /campaigns/:campaignId/blocks/:digest` returns one canonical block.
 *
 * The compressed request body, the uncompressed block and the stored gzip are
 * measured separately. Bodies and idempotency keys never reach the log.
 */
import { isUtf8 } from "node:buffer";
import { gunzipSync } from "node:zlib";

import {
  canonicalize,
  parseVillageStorageBlock,
  VILLAGE_STORAGE_ORIGIN,
  type VillageStorageBlock,
  type VillageStorageError,
} from "@ai-fantasy/engine";
import type { FastifyInstance, FastifyPluginCallback, FastifyReply, FastifyRequest } from "fastify";

import { API_ERRORS, sendError, type ApiError } from "./errors.ts";
import { errorCodeOf } from "./fs-errors.ts";
import {
  storageBlockParams,
  storageCampaignParams,
  storageIdempotencyKeySchema,
  storagePublishBody,
  storageRevisionParams,
} from "./village-format.ts";
import type { VillageStorageStore, VillageStoreError } from "./village-store.ts";

/** Options of {@link villageRoutes}. */
export interface VillageRoutesOptions {
  readonly store: VillageStorageStore;
  /** Largest compressed request and decompressed block (`SESSION_BODY_LIMIT_BYTES`). */
  readonly bodyLimit: number;
}

type Handler = (request: FastifyRequest, reply: FastifyReply) => Promise<FastifyReply>;

interface StorageHttpError {
  readonly status: number;
  readonly error: ApiError;
}

const STORAGE_HTTP_ERRORS: ReadonlyMap<string, StorageHttpError> = new Map<
  string,
  StorageHttpError
>([
  ["INVALID_STORAGE_BLOCK", { status: 400, error: API_ERRORS.invalidStorageBlock }],
  ["UNSUPPORTED_STORAGE_VERSION", { status: 400, error: API_ERRORS.unsupportedStorageVersion }],
  ["STORAGE_BLOCK_UNCONFIRMED", { status: 400, error: API_ERRORS.storageBlockUnconfirmed }],
  ["INVALID_STORAGE_MANIFEST", { status: 400, error: API_ERRORS.invalidStorageManifest }],
  ["STORAGE_MANIFEST_UNCONFIRMED", { status: 400, error: API_ERRORS.storageManifestUnconfirmed }],
  ["INVALID_STORAGE_REQUEST", { status: 400, error: API_ERRORS.invalidStorageRequest }],
  ["STORAGE_CLASS_REFUSED", { status: 400, error: API_ERRORS.storageClassRefused }],
  ["BLOCK_MISSING", { status: 409, error: API_ERRORS.storageBlockMissing }],
  ["REVISION_CONFLICT", { status: 409, error: API_ERRORS.storageRevisionConflict }],
  ["IDEMPOTENCY_CONFLICT", { status: 409, error: API_ERRORS.storageIdempotencyConflict }],
  ["STORAGE_BUSY", { status: 409, error: API_ERRORS.storageBusy }],
  ["STORAGE_CORRUPT", { status: 409, error: API_ERRORS.storageCorrupt }],
  ["INVALID_STORAGE_INDEX", { status: 409, error: API_ERRORS.storageCorrupt }],
]);

function sendStorageError(reply: FastifyReply, error: VillageStorageError | VillageStoreError) {
  const mapped = STORAGE_HTTP_ERRORS.get(error.code) ?? {
    status: 409,
    error: API_ERRORS.storageCorrupt,
  };
  return sendError(reply, mapped.status, mapped.error);
}

type DecodedBlock =
  | { readonly outcome: "ok"; readonly text: string }
  | { readonly outcome: "too_large" }
  | { readonly outcome: "invalid" };

function decodeBlockBody(body: Buffer, contentType: string, limit: number): DecodedBlock {
  if (contentType.startsWith("application/gzip")) {
    try {
      const output = gunzipSync(body, { maxOutputLength: limit });
      return isUtf8(output)
        ? { outcome: "ok", text: output.toString("utf8") }
        : { outcome: "invalid" };
    } catch (error) {
      return errorCodeOf(error) === "ERR_BUFFER_TOO_LARGE"
        ? { outcome: "too_large" }
        : { outcome: "invalid" };
    }
  }
  return isUtf8(body) ? { outcome: "ok", text: body.toString("utf8") } : { outcome: "invalid" };
}

function parseCanonicalBlock(text: string): ResultBlock {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    return { ok: false, error: { code: "INVALID_STORAGE_BLOCK", field: "text" } };
  }
  const parsed = parseVillageStorageBlock(raw);
  if (!parsed.ok) return parsed;
  if (canonicalize(parsed.value) !== text) {
    return { ok: false, error: { code: "INVALID_STORAGE_BLOCK", field: "text" } };
  }
  return parsed;
}

type ResultBlock =
  | { readonly ok: true; readonly value: VillageStorageBlock }
  | { readonly ok: false; readonly error: VillageStorageError };

function storeBlock(store: VillageStorageStore, bodyLimit: number): Handler {
  return async (request, reply) => {
    const params = storageBlockParams.safeParse(request.params);
    if (!params.success) return sendError(reply, 400, API_ERRORS.invalidStorageId);
    const body = request.body;
    if (!(body instanceof Buffer)) {
      return sendError(reply, 400, API_ERRORS.invalidStorageBlock);
    }
    const contentType = request.headers["content-type"] ?? "";
    const decoded = decodeBlockBody(body, contentType, bodyLimit);
    if (decoded.outcome === "too_large") {
      return sendError(reply, 413, API_ERRORS.bodyTooLarge);
    }
    if (decoded.outcome === "invalid") {
      return sendError(reply, 400, API_ERRORS.invalidStorageBlock);
    }
    const parsed = parseCanonicalBlock(decoded.text);
    if (!parsed.ok) return sendStorageError(reply, parsed.error);
    const block = parsed.value;
    if (block.campaign !== params.data.campaignId || block.digest !== params.data.digest) {
      return sendStorageError(reply, { code: "STORAGE_BLOCK_UNCONFIRMED", field: "digest" });
    }
    const stored = await store.putBlock(params.data.campaignId, block, decoded.text);
    if (!stored.ok) return sendStorageError(reply, stored.error);
    return reply.send({
      digest: block.digest,
      revision: block.revision,
      sequence: block.sequence,
      previous: block.previous,
      duplicate: stored.value.duplicate,
      requestBytes: body.length,
      uncompressedBytes: Buffer.byteLength(decoded.text, "utf8"),
      payloadBytes: block.payloadBytes,
      storedBytes: stored.value.storedBytes,
    });
  };
}

function publishRevision(store: VillageStorageStore): Handler {
  return async (request, reply) => {
    const params = storageCampaignParams.safeParse(request.params);
    if (!params.success) return sendError(reply, 400, API_ERRORS.invalidStorageId);
    const body = storagePublishBody.safeParse(request.body);
    const key = storageIdempotencyKeySchema.safeParse(request.headers["idempotency-key"]);
    if (!body.success || !key.success) {
      return sendError(reply, 400, API_ERRORS.invalidStorageRequest);
    }
    const published = await store.publishRevision(params.data.campaignId, key.data, {
      expectedRevision: body.data.expectedRevision,
      blockDigests: body.data.blocks,
    });
    if (!published.ok) return sendStorageError(reply, published.error);
    return reply.send(published.value.receipt);
  };
}

function readHead(store: VillageStorageStore): Handler {
  return async (request, reply) => {
    const params = storageCampaignParams.safeParse(request.params);
    if (!params.success) return sendError(reply, 400, API_ERRORS.invalidStorageId);
    const index = await store.readIndex(params.data.campaignId);
    if (!index.ok) return sendStorageError(reply, index.error);
    if (index.value.pointer === null) {
      return sendError(reply, 404, API_ERRORS.campaignNotFound);
    }
    return reply.send({
      campaign: index.value.campaign,
      pointer: index.value.pointer,
      revisions: index.value.revisions,
    });
  };
}

function readRevision(store: VillageStorageStore): Handler {
  return async (request, reply) => {
    const params = storageRevisionParams.safeParse(request.params);
    if (!params.success) return sendError(reply, 400, API_ERRORS.invalidStorageId);
    const chain = await store.readRevisionChain(params.data.campaignId, params.data.revision);
    if (!chain.ok) {
      return chain.error.code === "STORAGE_NOT_FOUND"
        ? sendError(reply, 404, API_ERRORS.revisionNotFound)
        : sendStorageError(reply, chain.error);
    }
    const manifests = chain.value;
    const last = manifests[manifests.length - 1];
    return reply.send({
      campaign: params.data.campaignId,
      revision: params.data.revision,
      root: last?.root ?? VILLAGE_STORAGE_ORIGIN,
      manifests,
    });
  };
}

function readBlock(store: VillageStorageStore): Handler {
  return async (request, reply) => {
    const params = storageBlockParams.safeParse(request.params);
    if (!params.success) return sendError(reply, 400, API_ERRORS.invalidStorageId);
    const read = await store.readBlock(params.data.campaignId, params.data.digest);
    if (!read.ok) return sendStorageError(reply, read.error);
    if (read.value === undefined) return sendError(reply, 404, API_ERRORS.blockNotFound);
    return reply.send(read.value.block);
  };
}

function acceptBlockBodies(app: FastifyInstance): void {
  app.removeAllContentTypeParsers();
  app.addContentTypeParser("application/gzip", { parseAs: "buffer" }, (_request, body, done) => {
    done(null, body);
  });
  app.addContentTypeParser("application/json", { parseAs: "buffer" }, (_request, body, done) => {
    done(null, body);
  });
}

/** Block uploads parse raw buffers; every other route keeps the JSON context. */
const blockRoutes: FastifyPluginCallback<VillageRoutesOptions> = (
  app,
  { store, bodyLimit },
  done,
) => {
  acceptBlockBodies(app);
  app.put("/campaigns/:campaignId/blocks/:digest", { bodyLimit }, storeBlock(store, bodyLimit));
  done();
};

const documentRoutes: FastifyPluginCallback<VillageRoutesOptions> = (
  app,
  { store, bodyLimit },
  done,
) => {
  app.removeContentTypeParser("text/plain");
  app.get("/campaigns/:campaignId", readHead(store));
  app.get("/campaigns/:campaignId/revisions/:revision", readRevision(store));
  app.get("/campaigns/:campaignId/blocks/:digest", readBlock(store));
  app.post("/campaigns/:campaignId/revisions", { bodyLimit }, publishRevision(store));
  done();
};

/** The village storage routes; register with `prefix: "/api/village"`. */
export const villageRoutes: FastifyPluginCallback<VillageRoutesOptions> = (
  app,
  { store, bodyLimit },
  done,
) => {
  void app.register(blockRoutes, { store, bodyLimit });
  void app.register(documentRoutes, { store, bodyLimit });
  done();
};
