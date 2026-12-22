/** Annual VIL-03 storage sampler. One fresh reader per checkpoint, never concurrent. */
import { execFile } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { canonicalize, hashState } from "@ai-fantasy/engine";
import { z } from "zod";
import {
  anchorSchema,
  elapsed,
  FRAME_LIMIT,
  INDEX_NAME,
  peakMiB,
  readSchema,
  storageFailure,
  type PilotArchive,
  type PilotFrame,
  type PilotPublication,
  type PilotStorageMetrics,
  type PublicationCost,
} from "./pilot-storage-contract.ts";
import { writePilotArchive } from "./pilot-storage-write.ts";

export type { PilotFrame, PilotStorageMetrics } from "./pilot-storage-contract.ts";

const run = promisify(execFile);
const reader = fileURLToPath(new URL("./pilot-storage-read.ts", import.meta.url));
const answer = z.strictObject({
  reads: z.tuple([readSchema, readSchema]),
  state: z.unknown(),
  readerCpuMs: z.number().nonnegative(),
});
type Sample = z.infer<typeof answer>;

async function pair(directory: string, frame: PilotPublication, indexHash: string) {
  const anchor = anchorSchema.parse(frame);
  const request = JSON.stringify({ directory, anchor, indexHash });
  const { stdout } = await run(process.execPath, [reader, request], {
    encoding: "utf8",
    maxBuffer: FRAME_LIMIT + 65536,
  });
  const result = answer.parse(JSON.parse(stdout));
  const [cold, warm] = result.reads;
  if (cold.mode !== "cold" || warm.mode !== "warm" || cold.readBytes !== warm.readBytes)
    storageFailure("READ_ORDER");
  if (result.reads.some((read) => read.day !== anchor.day || read.stateHash !== anchor.stateHash))
    storageFailure("READ_ANCHOR");
  if (hashState(result.state) !== anchor.stateHash) storageFailure("STATE_HASH");
  return result;
}

function annual([a, b]: PilotArchive["frames"]): PublicationCost {
  return {
    encodeMs: a.encodeMs + b.encodeMs,
    snapshotMs: a.snapshotMs + b.snapshotMs,
    digestMs: a.digestMs + b.digestMs,
    compressMs: a.compressMs + b.compressMs,
    indexMs: a.indexMs + b.indexMs,
    commitMs: a.commitMs + b.commitMs,
    fsyncMs: a.fsyncMs + b.fsyncMs,
    verifyMs: a.verifyMs + b.verifyMs,
    overheadMs: a.overheadMs + b.overheadMs,
    totalMs: b.cumulativeMs,
    journalBytes: a.journalBytes + b.journalBytes,
    snapshotBytes: a.snapshotBytes + b.snapshotBytes,
    blockBytes: a.blockBytes + b.blockBytes,
    manifestBytes: a.manifestBytes + b.manifestBytes,
    indexBytes: a.indexBytes + b.indexBytes,
    canonicalBytes: b.cumulativeCanonicalBytes,
    compressedBytes: a.compressedBytes + b.compressedBytes,
    writtenBytes: b.cumulativeWrittenBytes,
    physicalBytes: b.cumulativePhysicalBytes,
    peakDiskBytes: b.peakDiskBytes,
  };
}

function summarize(
  archive: PilotArchive,
  old: Sample,
  latest: Sample,
  start: bigint,
): PilotStorageMetrics {
  const reads = [...old.reads, ...latest.reads];
  return {
    ...archive,
    ...annual(archive.frames),
    reads,
    coldOldMs: old.reads[0].elapsedMs,
    warmOldMs: old.reads[1].elapsedMs,
    coldLatestMs: latest.reads[0].elapsedMs,
    warmLatestMs: latest.reads[1].elapsedMs,
    peakMiB: reads.reduce((max, reading) => Math.max(max, reading.peakMiB), peakMiB()),
    readerCpuMs: old.readerCpuMs + latest.readerCpuMs,
    wallMs: elapsed(start),
  };
}

async function collect(directory: string, frames: readonly PilotFrame[]) {
  const archive = writePilotArchive(directory, frames);
  const old = await pair(directory, archive.frames[0], archive.indexHash);
  const latest = await pair(directory, archive.frames[1], archive.indexHash);
  const restored = [old.state, latest.state];
  if (restored.some((state, i) => canonicalize(state) !== canonicalize(frames[i]?.state)))
    storageFailure("STATE_HASH");
  return { archive, old, latest, restored };
}

/**
 * Persist the day-181 and day-365 cuts, verify both in two new Node processes,
 * and return the recovered states in their original order. Timings never enter the archive.
 */
export async function measurePilotStorage(
  frames: readonly PilotFrame[],
  parent = tmpdir(),
): Promise<{
  readonly metrics: PilotStorageMetrics;
  readonly restored: readonly unknown[];
}> {
  const start = process.hrtime.bigint();
  const directory = mkdtempSync(join(parent, "ai-fantasy-vil03-"));
  const result = await collect(directory, frames).catch((cause: unknown) => {
    if (existsSync(join(directory, INDEX_NAME))) {
      const short = basename(directory);
      process.stderr.write(
        `Erro: publicação interrompida — Solução: confira o índice preservado em TMPDIR/${short}.\n`,
      );
    } else {
      rmSync(directory, { recursive: true, force: true });
    }
    throw cause;
  });
  rmSync(directory, { recursive: true, force: true });
  const metrics = summarize(result.archive, result.old, result.latest, start);
  return { metrics, restored: result.restored };
}
