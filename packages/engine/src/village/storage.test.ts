import { describe, expect, it } from "vitest";

import { hashState } from "../session/hash.ts";
import {
  checkVillageStorageBlock,
  checkVillageStorageIndex,
  checkVillageStorageManifest,
  checkVillageStorageRevision,
  confirmVillageStorageManifest,
  lookupVillageStoragePublication,
  parseVillageStorageBlock,
  parseVillageStorageIndex,
  parseVillageStorageManifest,
  publishVillageStorageRevision,
  sealVillageStorageBlock,
  VILLAGE_STORAGE_CLASSES,
  VILLAGE_STORAGE_CLASS_RULES,
  VILLAGE_STORAGE_ERROR_CODES,
  VILLAGE_STORAGE_FORMAT_VERSION,
  VILLAGE_STORAGE_ORIGIN,
} from "./storage.ts";
import {
  emptyStorageIndex,
  must,
  mustError,
  STORAGE_CAMPAIGN,
  storageBlock,
  storageChain,
  storageManifest,
  manifestWithFirstPrevious,
  storagePublish,
  storageRequest,
} from "../../test/support/village-storage.ts";

describe("village chunked storage (ARQ-03)", () => {
  it("given a history block when sealed then its payload size, digest and canonical round trip are fixed", () => {
    const block = storageBlock("synthetic history ☕");

    expect(block).toMatchObject({
      formatVersion: VILLAGE_STORAGE_FORMAT_VERSION,
      storageClass: "HISTORY",
      campaign: STORAGE_CAMPAIGN,
      revision: 1,
      sequence: 0,
      previous: VILLAGE_STORAGE_ORIGIN,
      payloadBytes: Buffer.byteLength("synthetic history ☕", "utf8"),
    });
    expect(checkVillageStorageBlock(block)).toEqual({ ok: true, value: block });
    expect(parseVillageStorageBlock(JSON.parse(JSON.stringify(block)))).toEqual({
      ok: true,
      value: block,
    });
  });

  it("given a block with changed payload or an unsupported version when parsing then it is refused with a typed error", () => {
    const block = storageBlock("synthetic history");

    expect(
      mustError(
        parseVillageStorageBlock({
          ...block,
          payload: "changed",
          payloadBytes: Buffer.byteLength("changed", "utf8"),
        }),
      ),
    ).toMatchObject({ code: "STORAGE_BLOCK_UNCONFIRMED", field: "digest" });
    expect(mustError(parseVillageStorageBlock({ ...block, formatVersion: 2 }))).toMatchObject({
      code: "UNSUPPORTED_STORAGE_VERSION",
      version: 2,
    });
  });

  it("given a projection or presentation record when parsed as a chain block then the storage class is refused", () => {
    const block = storageBlock("private projection");

    expect(VILLAGE_STORAGE_CLASSES).toEqual(["HISTORY", "PROJECTION", "PRESENTATION"]);
    expect(VILLAGE_STORAGE_CLASS_RULES.HISTORY).toMatchObject({
      authoritative: true,
      inHistory: true,
    });
    expect(VILLAGE_STORAGE_CLASS_RULES.PROJECTION).toMatchObject({
      authoritative: false,
      inHistory: false,
      disposable: false,
    });
    expect(VILLAGE_STORAGE_CLASS_RULES.PRESENTATION).toMatchObject({
      authoritative: false,
      inHistory: false,
      disposable: true,
    });
    expect(parseVillageStorageBlock({ ...block, storageClass: "PROJECTION" })).toMatchObject({
      ok: false,
      error: { code: "STORAGE_CLASS_REFUSED", field: "storageClass" },
    });
    expect(parseVillageStorageBlock({ ...block, storageClass: "PRESENTATION" })).toMatchObject({
      ok: false,
      error: { code: "STORAGE_CLASS_REFUSED", field: "storageClass" },
    });
  });

  it("given blocks of one revision when confirming the manifest then the chain starts at the previous root and ends at the block root", () => {
    const blocks = storageChain(["first page", "second page"]);
    const manifest = storageManifest(blocks);

    expect(manifest.revision).toBe(1);
    expect(manifest.previousRevision).toBe(0);
    expect(manifest.previousRoot).toBe(VILLAGE_STORAGE_ORIGIN);
    expect(manifest.blocks.map((block) => block.digest)).toEqual(
      blocks.map((block) => block.digest),
    );
    expect(manifest.root).toBe(blocks[1]?.digest);
    expect(checkVillageStorageManifest(manifest)).toEqual({ ok: true, value: manifest });
    expect(parseVillageStorageManifest(JSON.parse(JSON.stringify(manifest)))).toEqual({
      ok: true,
      value: manifest,
    });
    expect(checkVillageStorageRevision(manifest, blocks)).toEqual({
      ok: true,
      value: manifest,
    });
  });

  it("given a manifest whose previous root is changed or a block is missing when checking then both are typed failures", () => {
    const blocks = storageChain(["first page", "second page"]);
    const manifest = storageManifest(blocks);

    expect(
      mustError(
        checkVillageStorageRevision(
          manifestWithFirstPrevious(manifest, "0000000000000000"),
          blocks,
        ),
      ),
    ).toMatchObject({ code: "INVALID_STORAGE_MANIFEST", field: "blocks" });
    expect(mustError(checkVillageStorageRevision(manifest, blocks.slice(0, 1)))).toMatchObject({
      code: "BLOCK_MISSING",
    });
  });

  it("given a first publication when published then the pointer, revision and receipt are confirmed together", () => {
    const blocks = storageChain(["first page", "second page"]);
    const published = storagePublish(emptyStorageIndex(), blocks);

    expect(published.reused).toBe(false);
    expect(published.index.pointer).toEqual({
      revision: 1,
      root: blocks[1]?.digest,
      manifest: published.receipt.manifest,
    });
    expect(published.index.revisions).toHaveLength(1);
    expect(published.index.revisions[0]).toMatchObject({
      revision: 1,
      previousRevision: 0,
      previousRoot: VILLAGE_STORAGE_ORIGIN,
      blockCount: 2,
      root: blocks[1]?.digest,
    });
    expect(published.receipt).toMatchObject({
      formatVersion: VILLAGE_STORAGE_FORMAT_VERSION,
      storageClass: "HISTORY",
      campaign: STORAGE_CAMPAIGN,
      revision: 1,
      expectedRevision: 0,
      blockCount: 2,
    });
    expect(published.receipt.payloadBytes).toBe(
      Buffer.byteLength("first page", "utf8") + Buffer.byteLength("second page", "utf8"),
    );
    expect(checkVillageStorageIndex(published.index)).toEqual({
      ok: true,
      value: published.index,
    });
    expect(parseVillageStorageIndex(JSON.parse(JSON.stringify(published.index)))).toEqual({
      ok: true,
      value: published.index,
    });
  });

  it("given a published revision when the same key and body are sent again then the same receipt is returned without publishing twice", () => {
    const blocks = storageChain(["first page"]);
    const first = storagePublish(emptyStorageIndex(), blocks, "same-key");
    const request = storageRequest(0, blocks);
    const manifest = storageManifest(blocks);
    const again = must(
      publishVillageStorageRevision({
        index: first.index,
        requestKey: "same-key",
        request,
        manifest,
      }),
    );

    expect(again.reused).toBe(true);
    expect(again.receipt).toEqual(first.receipt);
    expect(again.index).toEqual(first.index);
    expect(again.index.revisions).toHaveLength(1);
  });

  it("given the same key with another body when publishing then it is an idempotency conflict", () => {
    const blocks = storageChain(["first page"]);
    const first = storagePublish(emptyStorageIndex(), blocks, "same-key");
    const other = storageChain(["another page"]);
    const manifest = storageManifest(other);

    expect(
      mustError(
        publishVillageStorageRevision({
          index: first.index,
          requestKey: "same-key",
          request: storageRequest(0, other),
          manifest,
        }),
      ),
    ).toMatchObject({ code: "IDEMPOTENCY_CONFLICT" });
    expect(first.index.receipts).toHaveLength(1);
  });

  it("given a writer behind the current revision when publishing then the revision conflicts and the previous index stays intact", () => {
    const firstBlocks = storageChain(["first page"]);
    const first = storagePublish(emptyStorageIndex(), firstBlocks, "key-1");
    const secondBlocks = storageChain(["second page"]);
    const stale = storageRequest(0, secondBlocks);
    const manifest = storageManifest(secondBlocks);

    expect(lookupVillageStoragePublication(first.index, "key-2", stale)).toMatchObject({
      status: "STALE",
      error: { code: "REVISION_CONFLICT", expected: "0", actual: "1" },
    });
    expect(
      mustError(
        publishVillageStorageRevision({
          index: first.index,
          requestKey: "key-2",
          request: stale,
          manifest,
        }),
      ),
    ).toMatchObject({ code: "REVISION_CONFLICT" });
    expect(first.index.pointer?.revision).toBe(1);
    expect(first.index.revisions).toHaveLength(1);
  });

  it("given a publication whose manifest lacks a requested block when publishing then it is a typed missing-block conflict", () => {
    const blocks = storageChain(["first page", "second page"]);
    const manifest = storageManifest(blocks);
    const missing = {
      expectedRevision: 0,
      blockDigests: [blocks[0]?.digest ?? "", "1111111111111111"],
    };

    expect(
      mustError(
        publishVillageStorageRevision({
          index: emptyStorageIndex(),
          requestKey: "key-missing",
          request: missing,
          manifest,
        }),
      ),
    ).toMatchObject({ code: "BLOCK_MISSING" });
  });

  it("given an older writer after a new revision when reading the old manifest and blocks then both old and new stay complete", () => {
    const firstBlocks = storageChain(["first page"]);
    const first = storagePublish(emptyStorageIndex(), firstBlocks, "key-1");
    const secondBlocks = storageChain(["second page"], {
      revision: 2,
      previous: first.index.pointer?.root ?? VILLAGE_STORAGE_ORIGIN,
    });
    const second = storagePublish(first.index, secondBlocks, "key-2");

    expect(checkVillageStorageRevision(storageManifest(firstBlocks), firstBlocks)).toMatchObject({
      ok: true,
    });
    expect(
      checkVillageStorageRevision(
        storageManifest(secondBlocks, {
          previousRevision: 1,
          previousRoot: firstBlocks[0]?.digest ?? VILLAGE_STORAGE_ORIGIN,
        }),
        secondBlocks,
      ),
    ).toMatchObject({
      ok: true,
    });
    expect(second.index.pointer?.revision).toBe(2);
    expect(second.index.revisions.map((revision) => revision.revision)).toEqual([1, 2]);
    expect(second.index.revisions[0]?.root).toBe(firstBlocks[0]?.digest);
  });

  it("given an index with an unknown version or a broken pointer when parsed then it is refused before use", () => {
    const blocks = storageChain(["first page"]);
    const published = storagePublish(emptyStorageIndex(), blocks);

    expect(
      mustError(parseVillageStorageIndex({ ...published.index, formatVersion: 2 })),
    ).toMatchObject({ code: "UNSUPPORTED_STORAGE_VERSION", version: 2 });
    expect(
      mustError(
        parseVillageStorageIndex({
          ...published.index,
          pointer: {
            revision: 2,
            root: published.index.pointer?.root ?? "",
            manifest: published.index.pointer?.manifest ?? "",
          },
        }),
      ),
    ).toMatchObject({ code: "INVALID_STORAGE_INDEX", field: "pointer" });
  });

  it("given the error code table when reading it then every expected storage failure has a stable code", () => {
    expect(VILLAGE_STORAGE_ERROR_CODES).toEqual(
      expect.arrayContaining([
        "INVALID_STORAGE_BLOCK",
        "UNSUPPORTED_STORAGE_VERSION",
        "STORAGE_BLOCK_UNCONFIRMED",
        "INVALID_STORAGE_MANIFEST",
        "STORAGE_MANIFEST_UNCONFIRMED",
        "INVALID_STORAGE_INDEX",
        "STORAGE_CLASS_REFUSED",
        "BLOCK_MISSING",
        "REVISION_CONFLICT",
        "IDEMPOTENCY_CONFLICT",
      ]),
    );
  });

  it("given the publishing helpers when sealing the same block twice then the canonical digest does not depend on key order", () => {
    const block = storageBlock("deterministic payload");
    const shuffled = {
      payloadBytes: block.payloadBytes,
      payload: block.payload,
      previous: block.previous,
      sequence: block.sequence,
      revision: block.revision,
      campaign: block.campaign,
      storageClass: block.storageClass,
      formatVersion: block.formatVersion,
      digest: block.digest,
    };

    expect(
      sealVillageStorageBlock({
        campaign: block.campaign,
        revision: block.revision,
        sequence: block.sequence,
        previous: block.previous,
        payload: block.payload,
      }),
    ).toEqual({ ok: true, value: block });
    expect(hashState(shuffled)).toBe(hashState(block));
    expect(
      must(
        confirmVillageStorageManifest({
          campaign: STORAGE_CAMPAIGN,
          previousRevision: 0,
          previousRoot: VILLAGE_STORAGE_ORIGIN,
          blocks: [block],
        }),
      ).root,
    ).toBe(block.digest);
  });
});
