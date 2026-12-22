/** Offline, repeatable aggregates and limits from the VIL-03 development sample only. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { reconcilePilot, type Measurement } from "./pilot-evidence.ts";
import { pilotHash, pilotPlan, profile, type Cell } from "./pilot-plan.ts";

export { reconcilePilot } from "./pilot-evidence.ts";

/** Nearest rank for p95 and the unbiased paired sample variance. */
export function distribution(input: readonly number[]) {
  const values = [...input].sort((a, b) => a - b);
  const n = values.length;
  const mean = values.reduce((a, b) => a + b, 0) / n;
  const variance = values.reduce((a, x) => a + (x - mean) ** 2, 0) / (n - 1);
  const p95 = values[Math.ceil(n * 0.95) - 1];
  const min = values[0],
    max = values.at(-1);
  const a = values[Math.floor((n - 1) / 2)],
    b = values[Math.floor(n / 2)];
  if (
    n < 2 ||
    a === undefined ||
    b === undefined ||
    min === undefined ||
    max === undefined ||
    p95 === undefined ||
    !Number.isFinite(variance)
  )
    throw new Error("DISTRIBUTION");
  return { mean, p50: (a + b) / 2, p95, min, max, variance };
}

interface Estimate {
  mean: number;
  p95: number;
  delta: number;
  write: number;
  bytes: number;
  view: number;
}

/** Apply the margins published before the twelve openings. All inputs are in ms or bytes. */
export function deriveLimits(population: number, all: readonly Estimate[]) {
  if (!profile.populations.some((n) => n === population) || all.length !== profile.densities.length)
    throw new Error("INCOMPLETE");
  const largest = (key: keyof Estimate) => Math.max(...all.map((item) => item[key]));
  const bound = (value: number, floor: number, cap: number) =>
    Math.min(cap, Math.max(floor, Math.ceil(value)));
  const t = population * 0.6;
  return {
    population,
    meanSec: bound(largest("mean") / 100, t * 0.25, t * 0.6),
    p95Sec: bound(largest("p95") / 100, t * 0.5, t * 0.7),
    diagnosticSec: bound(largest("delta") / 250, 1, t * 0.1),
    writeSec: bound(largest("write") / 250, t * 0.1, t * 0.2),
    bytesMiB: bound((largest("bytes") * 4) / 1048576, 16, 256),
    screenMs: bound(largest("view") * 0.4, 50, 500) * 10,
    combinedSec: t,
    campaignMin: population / 2,
  };
}
function indicators(rows: Measurement[]) {
  const stat = (pick: (row: Measurement) => number) => distribution(rows.map(pick));
  return {
    off: stat((row) => row.off.ms),
    on: stat((row) => row.on.ms),
    delta: stat((row) => row.deltaMs),
    relative: stat((row) => (row.deltaMs * 100) / row.off.ms),
    deltaMiB: stat((row) => row.deltaMiB),
    offPerEventUs: stat((row) => row.off.perEventUs),
    onPerEventUs: stat((row) => row.on.perEventUs),
    offPerPersonDayUs: stat((row) => row.off.perPersonDayUs),
    onPerPersonDayUs: stat((row) => row.on.perPersonDayUs),
    combinedOff: stat((row) => row.off.ms + row.storage.totalMs),
    combinedOn: stat((row) => row.on.ms + row.storage.totalMs),
    publication: stat((row) => row.storage.totalMs),
    written: stat((row) => row.storage.writtenBytes),
    throughput: stat(
      (row) => ((row.storage.canonicalBytes / 1048576) * 1000) / row.storage.totalMs,
    ),
    view: stat(({ viewer: v }) => v.openMs + v.renderMs + v.readMs),
    open: stat((row) => row.viewer.openMs),
    render: stat((row) => row.viewer.renderMs),
    read: stat((row) => row.viewer.readMs),
    replay: stat((row) => row.replayMs),
    residual: stat((row) => row.residualMs),
    coldOld: stat((row) => row.storage.coldOldMs),
    coldLatest: stat((row) => row.storage.coldLatestMs),
    warmOld: stat((row) => row.storage.warmOldMs),
    warmLatest: stat((row) => row.storage.warmLatestMs),
    wall: stat((row) => row.ms),
    cpu: stat((row) => row.cpuMs),
    peak: stat((row) => row.peak),
  };
}

function parts<T extends string>(keys: readonly T[], rows: readonly Record<T, number>[]) {
  return Object.fromEntries(keys.map((k) => [k, distribution(rows.map((row) => row[k]))]));
}

const phases = [
  "setupMs",
  "calendarMs",
  "perceptionMs",
  "decisionMs",
  "settlementMs",
  "memoryMs",
  "sealMs",
  "diagnosticMs",
] as const;
const publication = [
  "encodeMs",
  "snapshotMs",
  "digestMs",
  "compressMs",
  "verifyMs",
  "indexMs",
  "commitMs",
  "fsyncMs",
  "overheadMs",
  "wallMs",
  "readerCpuMs",
  "peakDiskBytes",
  "physicalBytes",
  "canonicalBytes",
] as const;

function costs(rows: Measurement[]) {
  return {
    plain: parts(
      phases,
      rows.map((row) => row.off.costs),
    ),
    traced: parts(
      phases,
      rows.map((row) => row.on.costs),
    ),
    storage: parts(
      publication,
      rows.map((row) => row.storage),
    ),
    june: parts(
      phases,
      rows.map((row) => row.off.juneCosts),
    ),
    firstPublication: distribution(rows.map((row) => row.storage.frames[0].totalMs)),
    secondPublication: distribution(rows.map((row) => row.storage.frames[1].totalMs)),
  };
}

function snapshot(item: Measurement["storage"]["frames"][number]) {
  const {
    day,
    root,
    stateHash,
    journalBytes,
    snapshotBytes,
    records,
    writtenBytes,
    canonicalBytes,
    blocks,
  } = item;
  return {
    day,
    root,
    stateHash,
    journalBytes,
    snapshotBytes,
    records,
    writtenBytes,
    canonicalBytes,
    blocks,
  };
}

function byteSummary(storage: Measurement["storage"]) {
  const frames = storage.frames.map(snapshot);
  const reads = storage.reads.map((row) => row.readBytes);
  const {
    journalBytes,
    snapshotBytes,
    compressedBytes,
    manifestBytes,
    indexBytes,
    blockBytes,
    indexHash,
  } = storage;
  return {
    journalBytes,
    snapshotBytes,
    compressedBytes,
    manifestBytes,
    indexBytes,
    blockBytes,
    indexHash,
    frames,
    reads,
  };
}

function group(cell: Cell, all: Measurement[]) {
  const rows = all.filter((row) => row.cell.key.low === cell.key.low);
  const first = rows[0];
  if (!first || rows.length !== profile.repeats) throw new Error("CELL");
  const stats = indicators(rows);
  const { proof, storage, proofHash } = first;
  if (rows.some((row) => row.storage.indexHash !== storage.indexHash)) throw new Error("INDEX");
  const estimate = {
    mean: stats.off.mean,
    p95: stats.off.p95,
    delta: stats.delta.p95,
    write: stats.publication.p95,
    bytes: stats.written.p95,
    view: stats.view.p95,
  };
  const bytes = byteSummary(storage);
  const rates = {
    events: proof.operations / proof.turns,
    rows: 365 / proof.turns,
    participations: (2 * proof.encounters) / proof.turns,
    perRecord: bytes.journalBytes / 365,
    shocks: proof.deaths / proof.operations,
  };
  return {
    cell,
    proof,
    proofHash,
    bytes,
    rates,
    estimate,
    stats,
    costs: costs(rows),
    ids: rows.map((row) => row.id),
  };
}

/** Never emit the raw attempts, individual state or judgments. The output is safe to aggregate. */
export function summarizePilot(input: string) {
  const stream = input
    .trim()
    .split("\n")
    .map((line): unknown => JSON.parse(line));
  const { rows, ...metadata } = reconcilePilot(stream);
  const cells = pilotPlan().cells.map((cell) => group(cell, rows));
  const limits = profile.populations.map((n) =>
    deriveLimits(
      n,
      cells.filter((item) => item.cell.population === n).map((x) => x.estimate),
    ),
  );
  const suggestedPairs = Math.ceil(
    (7.84 * Math.max(...cells.map((x) => x.stats.delta.variance))) / 1000000,
  );
  const capture = createHash("sha256").update(input).digest("hex");
  return { pilotHash, capture, ...metadata, completed: rows.length, suggestedPairs, limits, cells };
}

if (import.meta.main) {
  const input = readFileSync(process.argv[2] ?? 0, "utf8");
  process.stdout.write(JSON.stringify(summarizePilot(input)) + "\n");
}
