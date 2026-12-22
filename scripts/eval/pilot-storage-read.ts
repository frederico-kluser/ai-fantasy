/** Independent integrity checks for one selected snapshot and its own incremental journal. */
import { readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
import {
  canonicalize,
  checkVillageStorageRevision,
  hashState,
  parseVillageStorageIndex,
  parseVillageStorageManifest,
  villageStorageBlockSchema,
  type VillageStorageBlockRef,
  type VillageStorageManifest,
} from "@ai-fantasy/engine";
import { z } from "zod";
import {
  anchorSchema,
  BLOCK_LIMIT,
  digest,
  elapsed,
  FRAME_LIMIT,
  INDEX_NAME,
  peakMiB,
  storageFailure,
  type PilotAnchor,
  type PilotRead,
} from "./pilot-storage-contract.ts";

const snapshotSchema = z.strictObject({
  version: z.literal(1),
  day: z.int().positive(),
  stateHash: digest,
  state: z.unknown(),
});
const entry = z.strictObject({
  directory: z.string().min(1),
  anchor: anchorSchema,
  indexHash: digest,
});
type Request = z.infer<typeof entry>;

function source(directory: string) {
  let bytes = 0;
  return {
    load(name: string, limit: number) {
      const file = join(directory, name);
      if (statSync(file).size > limit) storageFailure("FILE_LIMIT");
      const data = readFileSync(file);
      bytes += data.byteLength;
      return data;
    },
    readBytes: () => bytes,
  };
}
type Source = ReturnType<typeof source>;

function canonicalDocument(data: Buffer): unknown {
  const document: unknown = JSON.parse(data.toString("utf8"));
  if (!data.equals(Buffer.from(canonicalize(document)))) storageFailure("NON_CANONICAL");
  return document;
}

function select(files: Source, anchor: PilotAnchor, indexHash: string) {
  const raw = canonicalDocument(files.load(INDEX_NAME, BLOCK_LIMIT));
  const index = parseVillageStorageIndex(raw);
  if (!index.ok || hashState(index.value) !== indexHash) storageFailure("INDEX");
  const row = index.value.revisions[anchor.revision - 1];
  if (!row || row.root !== anchor.root || row.manifest !== anchor.manifest)
    storageFailure("REVISION");
  const body = canonicalDocument(files.load(row.manifest + ".json", BLOCK_LIMIT));
  const manifest = parseVillageStorageManifest(body);
  if (!manifest.ok || manifest.value.confirmation !== anchor.manifest) storageFailure("MANIFEST");
  return manifest.value;
}

function segment(files: Source, ref: VillageStorageBlockRef) {
  const limit = 6 * BLOCK_LIMIT + 4096;
  if (ref.payloadBytes > BLOCK_LIMIT || ref.blockBytes > limit) storageFailure("BLOCK_LIMIT");
  const packed = files.load(ref.digest + ".gz", limit);
  try {
    const bytes = gunzipSync(packed, { maxOutputLength: ref.blockBytes });
    const raw = canonicalDocument(bytes);
    const block = villageStorageBlockSchema.parse(raw);
    if (block.digest !== ref.digest) storageFailure("DIGEST");
    return block;
  } catch {
    return storageFailure("BLOCK");
  }
}

function payload(files: Source, manifest: VillageStorageManifest) {
  const bytes = manifest.blocks.reduce((n, ref) => n + ref.payloadBytes, 0);
  if (bytes > FRAME_LIMIT) storageFailure("FRAME_LIMIT");
  const blocks = manifest.blocks.map((ref) => segment(files, ref));
  const checked = checkVillageStorageRevision(manifest, blocks);
  if (!checked.ok) storageFailure(checked.error.code);
  return blocks.map((block) => block.payload).join("");
}

/** Check the selected cut against externally retained commitments before returning a state. */
export function readPilotFrame(directory: string, anchor: PilotAnchor, indexHash: string) {
  const files = source(directory);
  const manifest = select(files, anchor, indexHash);
  const data = payload(files, manifest);
  const separator = data.indexOf("\n");
  if (separator < 0) storageFailure("SNAPSHOT");
  const snapshot = snapshotSchema.parse(JSON.parse(data.slice(0, separator)));
  const journal = z.array(z.unknown()).parse(JSON.parse(data.slice(separator + 1)));
  if (snapshot.day !== anchor.day) storageFailure("DAYS");
  if (snapshot.stateHash !== anchor.stateHash || hashState(snapshot.state) !== anchor.stateHash)
    storageFailure("STATE_HASH");
  return { state: snapshot.state, journal, readBytes: files.readBytes() };
}

function cpuMs(prior?: NodeJS.CpuUsage) {
  const { user, system } = process.cpuUsage(prior);
  return (user + system) / 1000;
}

function reopen(request: Request, mode: PilotRead["mode"]) {
  const { directory, anchor, indexHash } = request;
  const before = process.cpuUsage();
  const start = process.hrtime.bigint();
  const restored = readPilotFrame(directory, anchor, indexHash);
  const elapsedMs = elapsed(start);
  const sample: PilotRead = {
    mode,
    day: anchor.day,
    stateHash: anchor.stateHash,
    readBytes: restored.readBytes,
    elapsedMs,
    cpuMs: cpuMs(before),
    peakMiB: peakMiB(),
  };
  return { sample, state: restored.state };
}

/** First contact with the archive occurs inside the cold timer. Reopen immediately afterward. */
export function observeReads(input: unknown) {
  const request = entry.parse(input);
  const cold = reopen(request, "cold").sample;
  const warm = reopen(request, "warm");
  return { reads: [cold, warm.sample], state: warm.state, readerCpuMs: cpuMs() };
}

if (import.meta.main) {
  const request: unknown = JSON.parse(process.argv[2] ?? "null");
  process.stdout.write(JSON.stringify(observeReads(request)));
}
