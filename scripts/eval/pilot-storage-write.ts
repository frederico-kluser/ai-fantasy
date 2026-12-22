/** VIL-03 publication using the integer engine codec, direct files and explicit I/O phases. */
import { gzipSync } from "node:zlib";
import {
  canonicalize,
  confirmVillageStorageManifest,
  emptyVillageStorageIndex,
  hashState,
  publishVillageStorageRevision,
  sealVillageStorageBlock,
  VILLAGE_STORAGE_ORIGIN,
  type VillageCampaignId,
  type VillageStorageBlock,
  type VillageStorageIndex,
  type VillageStorageManifest,
} from "@ai-fantasy/engine";
import {
  BLOCK_LIMIT,
  FRAME_LIMIT,
  charges,
  elapsed,
  measured,
  storageFailure,
  type Charges,
  type PilotArchive,
  type PilotFrame,
  type PilotPublication,
} from "./pilot-storage-contract.ts";
import { PilotFiles } from "./pilot-storage-files.ts";
export { checkDiskLimit } from "./pilot-storage-files.ts";

const campaign = 1 as VillageCampaignId;

/** The boundary may fall inside a UTF-8 sequence. Move back only to its leading byte. */
function fragments(payload: Buffer) {
  const chunks: string[] = [];
  let start = 0;
  while (start < payload.byteLength) {
    let end = Math.min(start + BLOCK_LIMIT, payload.byteLength);
    while (end < payload.byteLength && ((payload[end] ?? 0) & 0xc0) === 0x80) end -= 1;
    chunks.push(payload.toString("utf8", start, end));
    start = end;
  }
  return chunks;
}

function encode(frame: PilotFrame, cost: Charges) {
  const stateHash = measured(cost, "digestMs", () => hashState(frame.state));
  const snapshot = measured(cost, "snapshotMs", () =>
    Buffer.from(
      canonicalize({
        version: 1,
        day: frame.day,
        stateHash,
        state: frame.state,
      }),
    ),
  );
  return measured(cost, "encodeMs", () => {
    const journal = Buffer.from(canonicalize(frame.journal));
    if (snapshot.byteLength + journal.byteLength + 1 > FRAME_LIMIT) storageFailure("FRAME_LIMIT");
    const chunks = fragments(Buffer.concat([snapshot, Buffer.from("\n"), journal]));
    return {
      chunks,
      stateHash,
      snapshotBytes: snapshot.byteLength,
      journalBytes: journal.byteLength,
    };
  });
}

function seal(parts: readonly string[], index: VillageStorageIndex) {
  const blocks: VillageStorageBlock[] = [];
  let previous = index.pointer?.root ?? VILLAGE_STORAGE_ORIGIN;
  for (const payload of parts) {
    const block = sealVillageStorageBlock({
      campaign,
      revision: index.revisions.length + 1,
      sequence: blocks.length,
      previous,
      payload,
    });
    if (!block.ok) storageFailure(block.error.code);
    blocks.push(block.value);
    previous = block.value.digest;
  }
  return blocks;
}

function verified(index: VillageStorageIndex, blocks: readonly VillageStorageBlock[]) {
  const result = confirmVillageStorageManifest({
    campaign,
    previousRevision: index.revisions.length,
    previousRoot: index.pointer?.root ?? VILLAGE_STORAGE_ORIGIN,
    blocks,
  });
  if (!result.ok) storageFailure(result.error.code);
  return result.value;
}

function publication(index: VillageStorageIndex, manifest: VillageStorageManifest) {
  const result = publishVillageStorageRevision({
    index,
    manifest,
    requestKey: `pilot-${manifest.root}`,
    request: {
      expectedRevision: index.revisions.length,
      blockDigests: manifest.blocks.map((block) => block.digest),
    },
  });
  if (!result.ok) storageFailure(result.error.code);
  const next = result.value.index;
  return {
    next,
    indexHash: hashState(next),
    indexFile: Buffer.from(canonicalize(next)),
    manifestFile: Buffer.from(canonicalize(manifest)),
  };
}

function writeBlocks(files: PilotFiles, blocks: readonly VillageStorageBlock[], cost: Charges) {
  let blockBytes = 0;
  let compressedBytes = 0;
  for (const block of blocks) {
    const body = measured(cost, "encodeMs", () => Buffer.from(canonicalize(block)));
    const packed = measured(cost, "compressMs", () => gzipSync(body, { level: 3 }));
    files.put(block.digest + ".gz", packed, cost);
    blockBytes += body.byteLength;
    compressedBytes += packed.byteLength;
  }
  return { blockBytes, compressedBytes };
}

interface Writer {
  readonly files: PilotFiles;
  index: VillageStorageIndex;
  indexBytes: number;
  previous: PilotPublication | null;
}

function append(writer: Writer, frame: PilotFrame, cost: Charges) {
  const { index, files } = writer;
  const { chunks, ...source } = encode(frame, cost);
  const blocks = measured(cost, "digestMs", () => seal(chunks, index));
  const manifest = measured(cost, "verifyMs", () => verified(index, blocks));
  const publicationData = measured(cost, "indexMs", () => publication(index, manifest));
  const sizes = writeBlocks(files, blocks, cost);
  const { manifestFile, indexFile, next, indexHash } = publicationData;
  files.put(manifest.confirmation + ".json", manifestFile, cost);
  files.commit(indexFile, cost);
  const indexBytes = indexFile.byteLength - writer.indexBytes;
  writer.index = next;
  writer.indexBytes = indexFile.byteLength;
  return {
    indexHash,
    manifest,
    sizes: { ...source, ...sizes, indexBytes, manifestBytes: manifestFile.byteLength },
  };
}

function save(writer: Writer, frame: PilotFrame, day: 181 | 365) {
  const start = process.hrtime.bigint();
  const cost = charges();
  const { files, previous } = writer;
  const { manifest, indexHash, sizes } = append(writer, frame, cost);
  const canonicalBytes = sizes.blockBytes + sizes.manifestBytes + sizes.indexBytes;
  const totalMs = elapsed(start);
  const row: PilotPublication = {
    ...cost,
    ...sizes,
    canonicalBytes,
    totalMs,
    overheadMs: totalMs - Object.values(cost).reduce((sum, value) => sum + value, 0),
    day,
    revision: manifest.revision,
    previousRoot: manifest.previousRoot,
    root: manifest.root,
    manifest: manifest.confirmation,
    blocks: manifest.blocks.length,
    records: frame.journal.length,
    peakDiskBytes: files.peakDiskBytes,
    physicalBytes: files.physicalBytes - (previous?.cumulativePhysicalBytes ?? 0),
    writtenBytes: files.writtenBytes - (previous?.cumulativeWrittenBytes ?? 0),
    cumulativeMs: totalMs + (previous?.cumulativeMs ?? 0),
    cumulativeCanonicalBytes: canonicalBytes + (previous?.cumulativeCanonicalBytes ?? 0),
    cumulativePhysicalBytes: files.physicalBytes,
    cumulativeWrittenBytes: files.writtenBytes,
  };
  writer.previous = row;
  return { row, indexHash };
}

/** Publish a prefix and its single extension in a new isolated working directory. */
export function writePilotArchive(directory: string, frames: readonly PilotFrame[]): PilotArchive {
  const [old, latest] = frames;
  if (frames.length !== 2 || old?.day !== 181 || latest?.day !== 365) storageFailure("DAYS");
  const writer: Writer = {
    files: new PilotFiles(directory),
    index: emptyVillageStorageIndex(campaign),
    indexBytes: 0,
    previous: null,
  };
  const first = save(writer, old, 181);
  const last = save(writer, latest, 365);
  return { frames: [first.row, last.row], indexHash: last.indexHash };
}
