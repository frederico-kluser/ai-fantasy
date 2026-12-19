import { describe, expect, it } from "vitest";

import { temporaryFolder } from "../test/support.ts";
import {
  blockAt,
  blockText,
  chainRoot,
  indexBusyIo,
  mustOk,
  storageChain,
} from "../test/village-storage.ts";
import { createVillageStorageStore } from "./village-store.ts";

const MAX_BLOCK = 33_554_432;

describe("village storage store (atomic index and manifest)", () => {
  it("given a manifest written but the index rename busy when publishing then the old index stays published", async () => {
    const dataDir = temporaryFolder();
    const store = createVillageStorageStore(dataDir, { maxBlockBytes: MAX_BLOCK });
    const firstBlocks = storageChain(["base page"]);
    const nextBlocks = storageChain(["next page"], {
      revision: 2,
      previous: chainRoot(firstBlocks),
    });
    const campaign = blockAt(firstBlocks, 0).campaign;
    mustOk(
      await store.putBlock(campaign, blockAt(firstBlocks, 0), blockText(blockAt(firstBlocks, 0))),
    );
    mustOk(
      await store.publishRevision(campaign, "base", {
        expectedRevision: 0,
        blockDigests: [blockAt(firstBlocks, 0).digest],
      }),
    );
    mustOk(
      await store.putBlock(campaign, blockAt(nextBlocks, 0), blockText(blockAt(nextBlocks, 0))),
    );

    const busyStore = createVillageStorageStore(dataDir, {
      maxBlockBytes: MAX_BLOCK,
      io: indexBusyIo(),
    });
    const failed = await busyStore.publishRevision(campaign, "next", {
      expectedRevision: 1,
      blockDigests: [blockAt(nextBlocks, 0).digest],
    });
    const index = await store.readIndex(campaign);
    const nextRevision = await store.readRevisionChain(campaign, 2);

    expect(failed).toEqual({ ok: false, error: { code: "STORAGE_BUSY" } });
    expect(index).toMatchObject({ ok: true, value: { pointer: { revision: 1 } } });
    expect(nextRevision).toEqual({ ok: false, error: { code: "STORAGE_NOT_FOUND" } });
  });
});
