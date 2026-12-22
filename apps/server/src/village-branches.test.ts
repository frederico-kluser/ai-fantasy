import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { temporaryFolder } from "../test/support.ts";
import {
  blockFile,
  blockText,
  indexBusyIo,
  mustOk,
  storageBlock,
} from "../test/village-storage.ts";
import { createVillageBranchStore } from "./village-branches.ts";
import { createVillageStorageStore } from "./village-store.ts";

const options = { maxBlockBytes: 1024 };

async function fixture() {
  const dir = temporaryFolder();
  const source = createVillageStorageStore(dir, options);
  const start = storageBlock("pending");
  const campaign = start.campaign;
  mustOk(await source.putBlock(campaign, start, blockText(start)));
  const { receipt } = mustOk(
    await source.publishRevision(campaign, "first", {
      expectedRevision: 0,
      blockDigests: [start.digest],
    }),
  );
  const cut = { revision: receipt.revision, root: receipt.root, manifest: receipt.manifest };
  const command = {
    campaign,
    ancestor: 0,
    branch: 1,
    cut,
    choices: { low: 3, high: 7 },
    sharedShock: null,
  };
  const branches = createVillageBranchStore(dir, options);
  const due = storageBlock("paid", { revision: 2, previous: cut.root });
  const append = { campaign, branch: 2, requestKey: "first", blocks: [due] };
  return { dir, source, branches, start, campaign, command, append, due };
}

describe("village branch archives", () => {
  it("given two forks before a payment when only the second advances then reverse reopen keeps effects private", async () => {
    const { dir, source, branches, campaign, command, append, due } = await fixture();
    const first = mustOk(await branches.fork(command));
    mustOk(await branches.fork({ ...command, branch: 2 }));
    expect(mustOk(await branches.append(append)).reused).toBe(false);
    const reopened = createVillageBranchStore(dir, options);
    const second = mustOk(await reopened.open(campaign, 2));
    expect(second.index.pointer?.revision).toBe(2);
    expect(mustOk(await reopened.open(campaign, 1))).toStrictEqual(first);
    expect(mustOk(await source.readIndex(campaign)).pointer).toStrictEqual(command.cut);
    expect(mustOk(await reopened.read(campaign, 2, due.digest))?.block.payload).toBe("paid");
    expect(mustOk(await reopened.read(campaign, 1, due.digest))).toBeUndefined();
    expect(mustOk(await source.readBlock(campaign, due.digest))).toBeUndefined();
  });

  it("given a confirmed suffix when replaying its fork and write then the suffix and receipt survive", async () => {
    const { branches, command, append } = await fixture();
    const other = { ...command, branch: 2 };
    mustOk(await branches.fork(other));
    const published = mustOk(await branches.append(append));
    expect(mustOk(await branches.fork(other)).index.pointer?.revision).toBe(2);
    expect(mustOk(await branches.append(append))).toStrictEqual({ ...published, reused: true });
  });

  it("given competing origins when naming one branch then only the first origin is installed", async () => {
    const { branches, command } = await fixture();
    const other = { ...command, choices: { low: 99, high: 9 } };
    const [one, two] = await Promise.all([branches.fork(command), branches.fork(other)]);
    expect(mustOk(one).manifest.choices).toEqual(command.choices);
    expect(two).toMatchObject({ ok: false, error: { code: "BRANCH_EXISTS" } });
  });

  it("given a nested fork when its grandparent file is damaged then the saved copies still open", async () => {
    const { branches, dir, campaign, start, command } = await fixture();
    mustOk(await branches.fork(command));
    const nested = mustOk(await branches.fork({ ...command, ancestor: 1, branch: 2 }));
    writeFileSync(blockFile(dir, String(campaign), start.digest), "corrupt");
    expect(mustOk(await branches.open(campaign, 2))).toStrictEqual(nested);
    expect((await branches.fork({ ...command, branch: 3 })).ok).toBe(false);
  });

  it("given a busy index when installing then no partial branch is visible and a fresh attempt works", async () => {
    const { branches, dir, campaign, command } = await fixture();
    const busy = createVillageBranchStore(dir, { ...options, io: indexBusyIo() });
    expect(await busy.fork(command)).toMatchObject({ ok: false, error: { code: "STORAGE_BUSY" } });
    expect(existsSync(join(dir, "village", "campaigns", String(campaign), "branches", "1"))).toBe(
      false,
    );
    expect((await branches.fork(command)).ok).toBe(true);
  });

  it("given invalid identifiers or an altered seal when opening then no data is exposed", async () => {
    const { dir, branches, command, campaign } = await fixture();
    mustOk(await branches.fork(command));
    expect((await branches.open(campaign, "../1")).ok).toBe(false);
    expect((await branches.open(8, 1)).ok).toBe(false);
    expect((await branches.read(campaign, 1, "../origin")).ok).toBe(false);
    writeFileSync(
      join(dir, "village", "campaigns", String(campaign), "branches", "1", "origin.json"),
      "{}",
    );
    expect((await branches.open(campaign, 1)).ok).toBe(false);
  });

  it("given a prefix or foreign block when appending then the index stays unchanged", async () => {
    const { branches, campaign, command, start, append } = await fixture();
    const first = mustOk(await branches.fork(command));
    const foreign = storageBlock("other", { revision: 2, previous: command.cut.root, campaign: 8 });
    expect((await branches.append({ ...append, branch: 1, blocks: [start] })).ok).toBe(false);
    expect((await branches.append({ ...append, branch: 1, blocks: [foreign] })).ok).toBe(false);
    expect(mustOk(await branches.open(campaign, 1))).toStrictEqual(first);
  });

  it("given two spellings of one directory when appends compete then only the first revision commits", async () => {
    const { dir, branches, command, append } = await fixture();
    const alias = createVillageBranchStore(`${dir}/.`, options);
    mustOk(await branches.fork({ ...command, branch: 2 }));
    const competing = storageBlock("unpaid", { revision: 2, previous: command.cut.root });
    const results = await Promise.all([
      branches.append(append),
      alias.append({ ...append, requestKey: "other", blocks: [competing] }),
    ]);
    expect(results[0].ok).toBe(true);
    expect(results[1].ok).toBe(false);
    expect(mustOk(await branches.read(command.campaign, 2, competing.digest))).toBeUndefined();
  });
});
