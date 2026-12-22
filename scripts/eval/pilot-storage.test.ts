import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { canonicalize, hashState } from "@ai-fantasy/engine";
import { expect, it, onTestFinished } from "vitest";
import { measurePilotStorage } from "./pilot-storage.ts";
import { readPilotFrame } from "./pilot-storage-read.ts";
import { checkDiskLimit, writePilotArchive } from "./pilot-storage-write.ts";

function isolatedDirectory() {
  const path = mkdtempSync(join(tmpdir(), "pilot-test-"));
  onTestFinished(() => {
    rmSync(path, { recursive: true, force: true });
  });
  return path;
}

const old = {
  day: 181,
  state: { people: 100, agenda: [{ id: 31, when: 182 }], nextDraw: 17 },
  journal: [
    { day: 1, name: "Moinho" },
    { day: 181, actor: 6 },
  ],
};
const latest = {
  day: 365,
  state: { people: 99, agenda: [{ id: 48, when: 366 }], nextDraw: 54 },
  journal: [{ day: 365, actor: 6 }],
};

it("given two snapshots when reopened in fresh and warm processes then both verified agendas return in order", async () => {
  const { metrics, restored } = await measurePilotStorage([old, latest]);
  const first = hashState(old.state);
  const last = hashState(latest.state);
  expect(restored).toEqual([old.state, latest.state]);
  expect(metrics).toHaveProperty("readerCpuMs", expect.any(Number));
  expect(metrics.frames).toMatchObject([
    { day: 181, revision: 1, records: 2, stateHash: first },
    { day: 365, revision: 2, records: 1, stateHash: last },
  ]);
  expect(metrics.frames[1].previousRoot).toBe(metrics.frames[0].root);
  const cpuMs: unknown = expect.any(Number);
  expect(metrics.reads).toMatchObject([
    { day: 181, mode: "cold", cpuMs, stateHash: first },
    { day: 181, mode: "warm", cpuMs, stateHash: first },
    { day: 365, mode: "cold", cpuMs, stateHash: last },
    { day: 365, mode: "warm", cpuMs, stateHash: last },
  ]);
  expect(metrics.journalBytes).toBe(
    Buffer.byteLength(canonicalize(old.journal)) + Buffer.byteLength(canonicalize(latest.journal)),
  );
  expect(metrics.canonicalBytes).toBe(
    metrics.blockBytes + metrics.manifestBytes + metrics.indexBytes,
  );
  expect(metrics.writtenBytes).toBe(
    metrics.compressedBytes +
      metrics.manifestBytes +
      metrics.indexBytes +
      metrics.frames[0].indexBytes,
  );
  expect(metrics.physicalBytes).toBeGreaterThan(0);
  expect(metrics.peakDiskBytes).toBeGreaterThanOrEqual(metrics.physicalBytes);
});

it("given a split UTF-8 journal when verifying its compressed segments then no byte is lost", () => {
  const directory = isolatedDirectory();
  const journal = [{ name: "🍂".repeat(131073) }];
  const archive = writePilotArchive(directory, [{ ...old, journal }, latest]);
  const [cut] = archive.frames;
  const point = readPilotFrame(directory, cut, archive.indexHash);
  expect(cut.blocks).toBe(2);
  expect(cut.compressedBytes).toBeLessThan(cut.journalBytes);
  expect(point.journal).toEqual(journal);
});

it("given a damaged final segment when restoring then the predecessor is still verifiable", () => {
  const directory = isolatedDirectory();
  const archive = writePilotArchive(directory, [old, latest]);
  const [first, last] = archive.frames;
  writeFileSync(join(directory, last.root + ".gz"), "damaged");
  expect(() => readPilotFrame(directory, last, archive.indexHash)).toThrow("PILOT_STORAGE_BLOCK");
  expect(readPilotFrame(directory, first, archive.indexHash).state).toEqual(old.state);
});

it("given a changed state commitment when checking a revision then no restored state escapes", () => {
  const directory = isolatedDirectory();
  const archive = writePilotArchive(directory, [old, latest]);
  const [first] = archive.frames;
  expect(() =>
    readPilotFrame(directory, { ...first, stateHash: hashState(latest.state) }, archive.indexHash),
  ).toThrow("PILOT_STORAGE_STATE_HASH");
});

it("given only the final day when collecting the archive then missing history blocks measurement", async () => {
  await expect(measurePilotStorage([latest])).rejects.toThrow("PILOT_STORAGE_DAYS");
});

it("given a full workspace when the next index would exceed its quota then the write is rejected", () => {
  expect(() => {
    checkDiskLimit(256 * 1024 * 1024, 1);
  }).toThrow("PILOT_STORAGE_DISK_LIMIT");
});

it("given a torn extension when storage stops after June then keep the previously published index", async () => {
  const parent = isolatedDirectory();
  const corrupt = { ...latest, state: { invalid: 0.5 } };
  await expect(measurePilotStorage([old, corrupt], parent)).rejects.toThrow(/safe integer/);
  const [kept] = readdirSync(parent);
  expect(kept).toMatch(/^ai-fantasy-vil03-/);
  const index = readFileSync(join(parent, String(kept), "index.json"), "utf8");
  expect(index).toContain('"revision":1');
  expect(index).not.toContain('"revision":2');
});
