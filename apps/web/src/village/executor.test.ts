import { describe, it, expect } from "vitest";
import {
  archive,
  ask,
  config,
  create,
  expectView,
  onward,
  open,
  resume,
} from "../../test/village.ts";
import { createVillageExecutor } from "./executor.ts";

describe("village calendar worker (OBSERV-01)", () => {
  it("given a manual founding without a key when confirmed then the actual population opens at the epoch", async () => {
    const disk = archive();
    const run = createVillageExecutor(disk.storage);
    const view = expectView(await run(ask(create)));
    expect(view).toMatchObject({
      campaign: 133,
      revision: 1,
      at: 0,
      date: "01/01/0001",
      homes: 25,
      workers: 50,
      config,
      block: "83a13e302b82857c",
    });
    expect(view.people).toHaveLength(100);
    expect(view.people[0]).not.toHaveProperty("family");
    expect(view).not.toHaveProperty("ledger");
    expect(disk.blocks).toHaveLength(1);
  });

  it("given a day limit when stopped and reopened then the first batch is the only committed progress", async () => {
    const disk = archive();
    const run = createVillageExecutor(disk.storage);
    await run(ask(create));
    const part = expectView(await run(ask(onward)));
    const restored = createVillageExecutor(disk.storage);
    expect(part).toMatchObject({
      revision: 2,
      at: 7776000,
      date: "01/04/0001",
      target: 31536000,
      targetDate: "01/01/0002",
    });
    expect(expectView(await restored(ask(open)))).toEqual(part);
    expect(expectView(await restored(ask(resume)))).toMatchObject({ revision: 3, at: 15552000 });
    expect(disk.blocks).toHaveLength(3);
  });

  it("given a lost publication response when reopening then the worker recovers exactly the durable cursor", async () => {
    const disk = archive();
    const run = createVillageExecutor(disk.storage);
    await run(ask(create));
    disk.loseReceipt();
    expect(await run(ask(onward))).toMatchObject({ ok: false, error: "OFFLINE" });
    expect(await run(ask(open))).toMatchObject({
      ok: true,
      view: { revision: 2, date: "01/04/0001" },
    });
    expect(disk.blocks).toHaveLength(2);
  });

  it.each(["29/02/0004", "01/01/0001", "02/01/0051", "2026-12-01"])(
    "given date %s when advancing then an invalid day leaves the previous cut",
    async (date) => {
      const disk = archive();
      const run = createVillageExecutor(disk.storage);
      const source = await run(ask(create));
      expect(await run(ask({ ...onward, date }))).toMatchObject({ ok: false, error: "DATE" });
      expect(await run(ask(open))).toEqual(source);
      expect(disk.blocks).toHaveLength(1);
    },
  );

  it("given a conflicting revision or campaign when advancing then another book cannot be overwritten", async () => {
    const disk = archive();
    const run = createVillageExecutor(disk.storage);
    await run(ask(create));
    expect(await run(ask({ ...onward, revision: 2 }))).toMatchObject({
      ok: false,
      error: "CONFLICT",
    });
    expect(await run(ask({ ...onward, campaign: 134 }))).toMatchObject({
      ok: false,
      error: "CONFLICT",
    });
    expect(disk.blocks).toHaveLength(1);
  });

  it.each([{ population: 301 }, { capacity: 3 }, { seed: -1 }, { seed: 2.5 }])(
    "given %j when founding then no partial record reaches storage",
    async (change) => {
      const disk = archive();
      const run = createVillageExecutor(disk.storage);
      expect(await run(ask({ ...create, config: { ...config, ...change } }))).toMatchObject({
        ok: false,
      });
      expect(disk.blocks).toEqual([]);
    },
  );

  it("given a protocol version not supported when receiving a command then no data is read or written", async () => {
    const disk = archive();
    const run = createVillageExecutor(disk.storage);
    expect(await run({ ...ask(open), v: 2 })).toMatchObject({ ok: false, error: "PROTOCOL" });
    expect(disk.storage.read).not.toHaveBeenCalled();
    expect(disk.storage.save).not.toHaveBeenCalled();
  });
});
