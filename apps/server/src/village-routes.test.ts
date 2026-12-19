import { existsSync, rmSync } from "node:fs";

import { describe, expect, it } from "vitest";

import { appForDataDir, capturedLog, FAKE_KEY, testApp, treeOf } from "../test/support.ts";
import {
  blockAt,
  blockFile,
  blockText,
  chainRoot,
  gzipText,
  manifestsOf,
  publish,
  readBlock,
  readHead,
  readRevision,
  receiptOf,
  STORAGE_CAMPAIGN_PATH,
  storageBlock,
  storageChain,
  uploadBlock,
  uploadChain,
  uploadCompressed,
} from "../test/village-storage.ts";

const TOO_LARGE = "BODY_TOO_LARGE";
const DEFAULT_LIMIT = 33_554_432;

function errorCode(response: { json: () => unknown }): unknown {
  return (response.json() as { error?: { code?: string } }).error?.code;
}

describe("village storage blocks (PUT /api/village/campaigns/:id/blocks/:digest)", () => {
  it("given a compressed history block when uploaded then request, stored and uncompressed bytes are measured", async () => {
    const block = storageBlock("primeira página do arquivo");
    const text = blockText(block);
    const body = gzipText(text);
    const { app, dataDir } = testApp();

    const response = await uploadBlock(app, block, body);

    expect({
      status: response.statusCode,
      body: response.json<unknown>(),
      stored: existsSync(blockFile(dataDir, STORAGE_CAMPAIGN_PATH, block.digest)),
    }).toEqual({
      status: 200,
      body: {
        digest: block.digest,
        revision: 1,
        sequence: 0,
        previous: block.previous,
        duplicate: false,
        requestBytes: body.length,
        uncompressedBytes: Buffer.byteLength(text, "utf8"),
        payloadBytes: Buffer.byteLength(block.payload, "utf8"),
        storedBytes: gzipText(text).length,
      },
      stored: true,
    });
  });

  it("given an uncompressed canonical block when uploaded then the request and uncompressed bytes are equal", async () => {
    const block = storageBlock("bloco sem compressão");
    const text = blockText(block);
    const { app } = testApp();

    const response = await uploadBlock(app, block, text, "application/json");

    expect({
      status: response.statusCode,
      requestBytes: response.json<{ requestBytes: number }>().requestBytes,
      uncompressedBytes: response.json<{ uncompressedBytes: number }>().uncompressedBytes,
    }).toEqual({
      status: 200,
      requestBytes: Buffer.byteLength(text, "utf8"),
      uncompressedBytes: Buffer.byteLength(text, "utf8"),
    });
  });

  it("given the same compressed block twice when uploaded then the second response is a duplicate", async () => {
    const block = storageBlock("retomada sem duplicata");
    const { app } = testApp();
    await uploadCompressed(app, block);

    const again = await uploadCompressed(app, block);

    expect({
      status: again.statusCode,
      duplicate: again.json<{ duplicate: boolean }>().duplicate,
    }).toEqual({ status: 200, duplicate: true });
  });

  it("given a projection block when uploaded then the history-only chain refuses it", async () => {
    const block = storageBlock("projeção privada");
    const privateBlock = { ...block, storageClass: "PROJECTION" };
    const { app } = testApp();

    const response = await uploadBlock(
      app,
      block,
      gzipText(JSON.stringify(privateBlock)),
      "application/gzip",
    );

    expect({
      status: response.statusCode,
      code: errorCode(response),
    }).toEqual({ status: 400, code: "STORAGE_CLASS_REFUSED" });
  });

  it("given a compressed body above the configured session limit when uploaded then the server answers 413", async () => {
    const block = storageBlock("limite comprimido");
    const { app } = testApp({ SESSION_BODY_LIMIT_BYTES: "64" });
    const body = gzipText(blockText(block));

    const response = await uploadBlock(app, block, body);

    expect({
      overLimit: body.length > 64,
      status: response.statusCode,
      code: errorCode(response),
    }).toEqual({ overLimit: true, status: 413, code: TOO_LARGE });
  });

  it("given a block above the default 32 MiB body limit as one request when uploaded then the server answers 413", async () => {
    const { app, dataDir } = testApp();
    const digest = "1111111111111111";
    const body = Buffer.alloc(DEFAULT_LIMIT + 1, 0x78);

    const response = await app.inject({
      method: "PUT",
      url: `/api/village/campaigns/${STORAGE_CAMPAIGN_PATH}/blocks/${digest}`,
      headers: { host: "127.0.0.1:4318", "content-type": "application/json" },
      payload: body,
    });

    expect({
      size: body.length,
      status: response.statusCode,
      code: errorCode(response),
      tree: treeOf(dataDir),
    }).toEqual({
      size: 33_554_433,
      status: 413,
      code: TOO_LARGE,
      tree: [],
    });
  });

  it("given a small body that expands above the session limit when decompressed then the server answers 413", async () => {
    const block = storageBlock("x".repeat(2000));
    const body = gzipText(blockText(block));
    const { app } = testApp({ SESSION_BODY_LIMIT_BYTES: "256" });

    const response = await uploadBlock(app, block, body);

    expect({
      compressedFits: body.length < 256,
      inflated: Buffer.byteLength(blockText(block), "utf8") > 256,
      status: response.statusCode,
      code: errorCode(response),
    }).toEqual({ compressedFits: true, inflated: true, status: 413, code: TOO_LARGE });
  });
});

describe("village storage revisions (POST /api/village/campaigns/:id/revisions)", () => {
  it("given two uploaded blocks when published then the receipt, manifest and pointer confirm the same chain", async () => {
    const blocks = storageChain(["first page", "second page"]);
    const { app } = testApp();
    await uploadChain(app, blocks);

    const response = await publish(app, blocks);

    expect({
      status: response.statusCode,
      receipt: receiptOf(response),
      head: (await readHead(app)).json<unknown>(),
      revision: (await readRevision(app, 1)).json<unknown>(),
    }).toMatchObject({
      status: 200,
      receipt: {
        formatVersion: 1,
        storageClass: "HISTORY",
        revision: 1,
        expectedRevision: 0,
        root: blocks[1]?.digest,
        blockCount: 2,
        payloadBytes:
          Buffer.byteLength("first page", "utf8") + Buffer.byteLength("second page", "utf8"),
      },
      head: {
        pointer: { revision: 1, root: blocks[1]?.digest },
        revisions: [{ revision: 1, previousRevision: 0, blockCount: 2, root: blocks[1]?.digest }],
      },
      revision: {
        revision: 1,
        root: blocks[1]?.digest,
        manifests: [{ revision: 1, root: blocks[1]?.digest }],
      },
    });
    expect((await readBlock(app, blockAt(blocks, 0).digest)).json<unknown>()).toEqual(
      blockAt(blocks, 0),
    );
  });

  it("given a published revision when the same key and body are sent again then the receipt is recovered and nothing is published twice", async () => {
    const blocks = storageChain(["first page"]);
    const { app } = testApp();
    await uploadChain(app, blocks);
    const first = await publish(app, blocks, { key: "same-key" });

    const again = await publish(app, blocks, { key: "same-key" });

    expect({
      status: again.statusCode,
      sameBody: again.body === first.body,
      revisions: (await readHead(app)).json<{ revisions: unknown[] }>().revisions.length,
    }).toMatchObject({
      status: 200,
      sameBody: true,
      revisions: 1,
    });
  });

  it("given the same key with another body when publishing then the conflict is typed and the old index stays", async () => {
    const firstBlocks = storageChain(["first page"]);
    const secondBlocks = storageChain(["another page"], {
      revision: 2,
      previous: chainRoot(firstBlocks),
    });
    const { app } = testApp();
    await uploadChain(app, firstBlocks);
    await uploadChain(app, secondBlocks);
    await publish(app, firstBlocks, { key: "shared-key" });

    const conflict = await publish(app, secondBlocks, {
      key: "shared-key",
      expectedRevision: 1,
    });

    expect({
      status: conflict.statusCode,
      code: errorCode(conflict),
      head: (await readHead(app)).json<{ pointer: { revision: number } }>().pointer.revision,
    }).toEqual({ status: 409, code: "IDEMPOTENCY_CONFLICT", head: 1 });
  });

  it("given a writer behind the current revision when publishing then the revision conflicts and the previous index stays", async () => {
    const firstBlocks = storageChain(["first page"]);
    const secondBlocks = storageChain(["second page"], {
      revision: 2,
      previous: chainRoot(firstBlocks),
    });
    const { app } = testApp();
    await uploadChain(app, firstBlocks);
    await uploadChain(app, secondBlocks);
    const firstReceipt = receiptOf(await publish(app, firstBlocks, { key: "key-1" }));

    const stale = await publish(app, secondBlocks, { key: "key-stale", expectedRevision: 0 });

    expect({
      status: stale.statusCode,
      code: errorCode(stale),
      head: (await readHead(app)).json<unknown>(),
    }).toMatchObject({
      status: 409,
      code: "REVISION_CONFLICT",
      head: {
        pointer: { revision: 1, root: firstBlocks[0]?.digest, manifest: firstReceipt.manifest },
        revisions: [{ revision: 1, root: firstBlocks[0]?.digest }],
      },
    });
  });

  it("given two writers on the same new revision when both publish then exactly one wins and the other conflicts", async () => {
    const firstBlocks = storageChain(["base page"]);
    const candidateA = storageChain(["candidate a"], {
      revision: 2,
      previous: chainRoot(firstBlocks),
    });
    const candidateB = storageChain(["candidate b"], {
      revision: 2,
      previous: chainRoot(firstBlocks),
    });
    const { app } = testApp();
    await uploadChain(app, firstBlocks);
    await uploadChain(app, candidateA);
    await uploadChain(app, candidateB);
    await publish(app, firstBlocks, { key: "base" });

    const responses = await Promise.all([
      publish(app, candidateA, { key: "writer-a", expectedRevision: 1 }),
      publish(app, candidateB, { key: "writer-b", expectedRevision: 1 }),
    ]);

    const winners = responses.filter((response) => response.statusCode === 200);
    const winner = winners[0]?.json<{ root: string; revision: number; manifest: string }>();
    expect({
      statuses: responses.map((response) => response.statusCode).sort(),
      winners: winners.length,
      head: (await readHead(app)).json<{
        pointer: { revision: number; root: string; manifest: string };
      }>().pointer,
    }).toEqual({
      statuses: [200, 409],
      winners: 1,
      head: { revision: 2, root: winner?.root, manifest: winner?.manifest },
    });
  });

  it("given a request whose block was never uploaded when publishing then the missing block is a typed conflict", async () => {
    const firstBlocks = storageChain(["base page"]);
    const missingBlocks = storageChain(["missing page"], {
      revision: 2,
      previous: chainRoot(firstBlocks),
    });
    const { app } = testApp();
    await uploadChain(app, firstBlocks);
    await publish(app, firstBlocks, { key: "base" });

    const response = await publish(app, missingBlocks, { key: "missing", expectedRevision: 1 });

    expect({
      status: response.statusCode,
      code: errorCode(response),
      head: (await readHead(app)).json<{ pointer: { revision: number } }>().pointer.revision,
    }).toEqual({ status: 409, code: "BLOCK_MISSING", head: 1 });
  });

  it(
    "given blocks whose payload total exceeds 32 MiB when each request is below the limit then the revision publishes",
    { timeout: 60_000 },
    async () => {
      const payloads = ["a", "b", "c"].map((letter) => letter.repeat(11 * 1024 * 1024));
      const blocks = storageChain(payloads);
      const { app } = testApp();
      await uploadChain(app, blocks);

      const response = await publish(app, blocks);

      expect({
        total: receiptOf(response).payloadBytes,
        each: blocks.map((block) => block.payloadBytes).every((bytes) => bytes < DEFAULT_LIMIT),
        status: response.statusCode,
      }).toEqual({
        total: 34_603_008,
        each: true,
        status: 200,
      });
    },
  );

  it("given a block uploaded without swapping the index when the server restarts then the old revision stays and the resend is a duplicate", async () => {
    const firstBlocks = storageChain(["base page"]);
    const nextBlocks = storageChain(["next page"], {
      revision: 2,
      previous: chainRoot(firstBlocks),
    });
    const { app, dataDir } = testApp();
    await uploadChain(app, firstBlocks);
    await publish(app, firstBlocks, { key: "base" });
    await uploadChain(app, nextBlocks);

    const restarted = appForDataDir(dataDir);
    const oldPointer = (await readHead(restarted)).json<{
      pointer: { revision: number };
    }>().pointer.revision;
    const duplicate = await uploadCompressed(restarted, blockAt(nextBlocks, 0));
    const published = await publish(restarted, nextBlocks, {
      key: "next",
      expectedRevision: 1,
    });

    expect({
      oldPointer,
      duplicateStatus: duplicate.statusCode,
      duplicate: duplicate.json<{ duplicate: boolean }>().duplicate,
      publishStatus: published.statusCode,
      head: (await readHead(restarted)).json<{ pointer: { revision: number } }>().pointer.revision,
    }).toMatchObject({
      oldPointer: 1,
      duplicateStatus: 200,
      duplicate: true,
      publishStatus: 200,
      head: 2,
    });
  });

  it("given a published revision when the response is lost and the request is resent after restart then the same receipt returns once", async () => {
    const firstBlocks = storageChain(["base page"]);
    const nextBlocks = storageChain(["next page"], {
      revision: 2,
      previous: chainRoot(firstBlocks),
    });
    const { app, dataDir } = testApp();
    await uploadChain(app, firstBlocks);
    await publish(app, firstBlocks, { key: "base" });
    await uploadChain(app, nextBlocks);
    const first = await publish(app, nextBlocks, { key: "next", expectedRevision: 1 });

    const restarted = appForDataDir(dataDir);
    const again = await publish(restarted, nextBlocks, { key: "next", expectedRevision: 1 });

    expect({
      statuses: [first.statusCode, again.statusCode],
      sameResponse: first.body === again.body,
      head: (await readHead(restarted)).json<{
        pointer: { revision: number };
        revisions: unknown[];
      }>(),
    }).toMatchObject({
      statuses: [200, 200],
      sameResponse: true,
      head: { pointer: { revision: 2 }, revisions: [{ revision: 1 }, { revision: 2 }] },
    });
  });
});

describe("village storage reads (old and new revisions)", () => {
  it("given a new revision when reading the old and the new revision then both keep their full manifests and blocks", async () => {
    const firstBlocks = storageChain(["old page"]);
    const secondBlocks = storageChain(["new page"], {
      revision: 2,
      previous: chainRoot(firstBlocks),
    });
    const { app } = testApp();
    await uploadChain(app, firstBlocks);
    await uploadChain(app, secondBlocks);
    await publish(app, firstBlocks, { key: "old" });
    await publish(app, secondBlocks, { key: "new", expectedRevision: 1 });

    const oldRevision = await readRevision(app, 1);
    const newRevision = await readRevision(app, 2);

    expect({
      old: manifestsOf(oldRevision).map((manifest) => manifest.revision),
      fresh: manifestsOf(newRevision).map((manifest) => manifest.revision),
      oldBlock: (await readBlock(app, blockAt(firstBlocks, 0).digest)).json<unknown>(),
      newBlock: (await readBlock(app, blockAt(secondBlocks, 0).digest)).json<unknown>(),
    }).toEqual({
      old: [1],
      fresh: [1, 2],
      oldBlock: firstBlocks[0],
      newBlock: secondBlocks[0],
    });
  });

  it("given a committed revision whose block file is missing when reading it then the conflict is typed and the old revision stays readable", async () => {
    const firstBlocks = storageChain(["old page"]);
    const secondBlocks = storageChain(["new page"], {
      revision: 2,
      previous: chainRoot(firstBlocks),
    });
    const { app, dataDir } = testApp();
    await uploadChain(app, firstBlocks);
    await uploadChain(app, secondBlocks);
    await publish(app, firstBlocks, { key: "old" });
    await publish(app, secondBlocks, { key: "new", expectedRevision: 1 });
    rmSync(blockFile(dataDir, STORAGE_CAMPAIGN_PATH, blockAt(secondBlocks, 0).digest));

    const broken = await readRevision(app, 2);
    const old = await readRevision(app, 1);

    expect({
      status: broken.statusCode,
      code: errorCode(broken),
      oldStatus: old.statusCode,
      oldManifests: manifestsOf(old).map((manifest) => manifest.revision),
    }).toEqual({
      status: 409,
      code: "BLOCK_MISSING",
      oldStatus: 200,
      oldManifests: [1],
    });
  });

  it("given an unknown campaign or revision when reading then the server answers 404", async () => {
    const { app } = testApp();
    const blocks = storageChain(["first page"]);
    await uploadChain(app, blocks);
    await publish(app, blocks);

    expect({
      revision: errorCode(await readRevision(app, 2)),
      missingCampaign: errorCode(await readHead(app, "99")),
    }).toEqual({ revision: "NOT_FOUND", missingCampaign: "NOT_FOUND" });
  });
});

describe("village storage privacy and configuration", () => {
  it("given a private payload and an idempotency key when requests are logged then neither the content nor the key reaches the log", async () => {
    const log = capturedLog();
    const { app } = testApp({ OPENROUTER_API_KEY: FAKE_KEY, LOG_LEVEL: "trace" }, { logger: log });
    const privateMarker = "conteudo-privado-marcador-arq03";
    const idempotencyKey = "idempotency-key-arq03";
    const block = storageBlock(privateMarker);
    await uploadCompressed(app, block);
    await publish(app, [block], { key: idempotencyKey });
    const all = log.lines.join("\n");

    expect({
      logged: log.lines.length > 0,
      content: all.includes(privateMarker),
      key: all.includes(idempotencyKey),
      openRouterKey: all.includes(FAKE_KEY),
    }).toEqual({ logged: true, content: false, key: false, openRouterKey: false });
  });

  it("given two campaigns in the same data folder when they use the same revision numbers then their indexes stay apart", async () => {
    const { app, dataDir } = testApp();
    const first = storageChain(["campaign seven"], { campaign: 7 });
    const second = storageChain(["campaign eight"], { campaign: 8 });
    await uploadChain(app, first, "7");
    await uploadChain(app, second, "8");
    await publish(app, first, { campaign: "7", key: "seven" });
    await publish(app, second, { campaign: "8", key: "eight" });

    expect({
      seven: (await readHead(app, "7")).json<{ campaign: number }>().campaign,
      eight: (await readHead(app, "8")).json<{ campaign: number }>().campaign,
      files: treeOf(dataDir).filter((path) => path.endsWith("index.json")),
    }).toEqual({
      seven: 7,
      eight: 8,
      files: ["village/campaigns/7/index.json", "village/campaigns/8/index.json"],
    });
  });
});
