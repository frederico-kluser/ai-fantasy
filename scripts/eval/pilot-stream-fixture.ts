/** Closed example with invented costs and no real measurements or simulated population. */
import { pilotHash, pilotPlan, profile, type Cell, type Pair } from "./pilot-plan.ts";

const hash = "0000000000000022";
const at = "2026-12-22T00:00:00.000Z";
const costs = {
  setupMs: 1,
  calendarMs: 0,
  perceptionMs: 0,
  decisionMs: 0,
  settlementMs: 0,
  memoryMs: 0,
  sealMs: 0,
  diagnosticMs: 0,
};
const off = {
  ms: 1,
  wallMs: 1,
  before: 5,
  after: 5,
  deltaMiB: 0,
  peak: 5,
  trace: hash,
  diagnostic: false,
  decisions: 0,
  costs,
  juneCosts: costs,
  perEventUs: 1,
  perPersonDayUs: 1,
};
const on = { ...off, diagnostic: true, decisions: 365 };
const frame = {
  root: hash,
  stateHash: hash,
  totalMs: 1,
  journalBytes: 100,
  snapshotBytes: 2,
  writtenBytes: 100,
  canonicalBytes: 102,
  blocks: 1,
};
const frames = [
  { ...frame, day: 181, records: 181 },
  { ...frame, day: 365, records: 184 },
];
const reading = { elapsedMs: 1, cpuMs: 1, peakMiB: 5, readBytes: 12, stateHash: hash };
const disk = {
  frames,
  indexHash: hash,
  peakMiB: 5,
  totalMs: 2,
  wallMs: 6,
  encodeMs: 0,
  snapshotMs: 0,
  digestMs: 0,
  compressMs: 0,
  verifyMs: 0,
  indexMs: 0,
  commitMs: 1,
  fsyncMs: 1,
  overheadMs: 0,
  journalBytes: 200,
  snapshotBytes: 4,
  blockBytes: 204,
  manifestBytes: 2,
  indexBytes: 2,
  canonicalBytes: 204,
  compressedBytes: 196,
  writtenBytes: 200,
  physicalBytes: 4096,
  peakDiskBytes: 4096,
  readerCpuMs: 4,
  coldLatestMs: 1,
  coldOldMs: 1,
  warmLatestMs: 1,
  warmOldMs: 1,
};

function sampleProof(cell: Cell) {
  const deaths = cell.density === "CRISIS" ? 2 : 0;
  const block = cell.key.low.toString(16).padStart(16, "0");
  function cut(day: number) {
    const until = day * 86400;
    const next = { address: { instant: until }, outcome: 1, key: cell.key };
    const residents = {
      count: cell.population - (day ? deaths : 0),
      personDays: cell.population * day - deaths * Math.max(0, day - 120),
    };
    return { hash, agenda: hash, next, census: { until, block, residents } };
  }
  const end = cut(365);
  return {
    start: cut(0),
    june: cut(181),
    end,
    block,
    journal: hash,
    turns: end.census.residents.personDays,
    work: 0,
    operations: 500000,
    maxOperations: 520,
    deaths,
    encounters: 0,
    pairs: 0,
    maxPairs: 0,
    maxMeetings: 0,
    peak: 0,
    inspected: 0,
    proposals: 0,
    meals: 0,
    rows: 0,
    rejected: 0,
    statements: 0,
    day121: { overdue: 0, payments: 0, deaths, evictions: [] },
  };
}

function fake(pair: Pair, swapped: boolean) {
  const reads = frames.flatMap(({ day }) => [
    { ...reading, day, mode: swapped ? "warm" : "cold" },
    { ...reading, day, mode: swapped ? "cold" : "warm" },
  ]);
  return {
    ...pair,
    source: "pilot",
    status: "completed",
    day: 365,
    ms: 11,
    cpuMs: 10,
    peak: 5,
    residualMs: 1,
    proof: sampleProof(pair.cell),
    off,
    on,
    deltaMs: 0,
    deltaMiB: 0,
    storage: { ...disk, reads },
    viewer: { openMs: 0, renderMs: 0, readMs: 1, wallMs: 1 },
    replayMs: 1,
    replay: { days: 184, hash },
  };
}

export function synthetic(swapped: boolean) {
  const { pairs, cells, warmups } = pilotPlan();
  const stream = [
    { source: "design", mode: "pilot", at, node: "synthetic", profile, pilotHash, pairs },
    ...cells.map((cell) => ({ source: "reference", cell, proof: sampleProof(cell) })),
    {
      source: "discard",
      launchMs: 1,
      version: "synthetic",
      discarded: { steps: 50, characters: 8 },
    },
    ...warmups.map((cell) => ({ source: "warmup", status: "completed", cell })),
    ...pairs.flatMap((pair) => [{ source: "start", id: pair.id, at }, fake(pair, swapped)]),
    { source: "end", at },
  ];
  return stream.map((item) => JSON.stringify(item)).join("\n");
}
