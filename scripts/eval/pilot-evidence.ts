/** Validate the ordered stream before any budget calculation. A failed run remains a private capture. */
import { isDeepStrictEqual } from "node:util";
import { hashState } from "@ai-fantasy/engine";
import { z } from "zod";
import { pilotHash, pilotPlan, profile, requireMeasurements, type Pair } from "./pilot-plan.ts";
import { digest, readSchema } from "./pilot-storage-contract.ts";

const count = z.int().nonnegative();
const ms = z.number().nonnegative();
const time = z.iso.datetime({ precision: 3 });
const yearCut = z.object({
  hash: digest,
  agenda: digest,
  next: z.object({
    address: z.object({ instant: count }),
    outcome: count,
    key: z.strictObject({ low: count, high: count }),
  }),
  census: z.object({
    until: count,
    block: digest,
    residents: z.object({ count, personDays: count }),
  }),
});
const proofSchema = z.object({
  start: yearCut,
  june: yearCut,
  end: yearCut,
  block: digest,
  journal: digest,
  turns: count,
  work: count,
  operations: count,
  maxOperations: count,
  deaths: count,
  encounters: count,
  pairs: count,
  maxPairs: count,
  maxMeetings: count,
  peak: count,
  inspected: count,
  proposals: count,
  meals: count,
  rows: count,
  rejected: count,
  statements: count,
  day121: z.object({
    overdue: count,
    payments: count,
    deaths: count,
    evictions: z.array(z.string()),
  }),
});
const phases = z.strictObject({
  setupMs: ms,
  calendarMs: ms,
  perceptionMs: ms,
  decisionMs: ms,
  settlementMs: ms,
  memoryMs: ms,
  sealMs: ms,
  diagnosticMs: ms,
});
const arm = z.strictObject({
  diagnostic: z.boolean(),
  ms,
  wallMs: ms,
  before: ms,
  after: ms,
  deltaMiB: z.number(),
  peak: ms,
  trace: digest,
  decisions: count,
  costs: phases,
  juneCosts: phases,
  perEventUs: ms,
  perPersonDayUs: ms,
});
const frame = z.object({
  day: count,
  root: digest,
  stateHash: digest,
  totalMs: ms,
  journalBytes: count,
  snapshotBytes: count,
  records: count,
  writtenBytes: count,
  canonicalBytes: count,
  blocks: count,
});
const storage = z.object({
  frames: z.tuple([frame, frame]),
  indexHash: digest,
  reads: z.array(readSchema).length(4),
  peakMiB: ms,
  totalMs: ms,
  wallMs: ms,
  encodeMs: ms,
  snapshotMs: ms,
  digestMs: ms,
  compressMs: ms,
  verifyMs: ms,
  indexMs: ms,
  commitMs: ms,
  fsyncMs: ms,
  overheadMs: z.number(),
  journalBytes: count,
  snapshotBytes: count,
  blockBytes: count,
  manifestBytes: count,
  indexBytes: count,
  canonicalBytes: count,
  compressedBytes: count,
  writtenBytes: count,
  physicalBytes: count,
  peakDiskBytes: count,
  readerCpuMs: ms,
  coldLatestMs: ms,
  coldOldMs: ms,
  warmLatestMs: ms,
  warmOldMs: ms,
});
const record = z.object({
  id: z.string(),
  source: z.literal("pilot"),
  status: z.literal("completed"),
  round: count,
  cell: z.unknown(),
  diagnosticFirst: z.boolean(),
  day: z.literal(365),
  ms,
  cpuMs: ms.max(profile.limits.cpuMs),
  peak: ms.max(profile.limits.memoryMiB),
  residualMs: z.number(),
  proof: z.unknown(),
  off: arm,
  on: arm,
  deltaMs: z.number(),
  deltaMiB: z.number(),
  storage,
  viewer: z.strictObject({ openMs: ms, renderMs: ms, readMs: ms, wallMs: ms }),
  replayMs: ms,
  replay: z.object({ days: z.literal(184), hash: digest }),
});
type Entry = z.infer<typeof record>;

function same(actual: unknown, expected: unknown, label: string) {
  if (!isDeepStrictEqual(actual, expected)) throw new Error("PILOT_" + label);
}

function checkPublication(row: Entry) {
  const disk = row.storage;
  const [june, end] = disk.frames;
  same([june.day, june.records, end.day, end.records], [181, 181, 365, 184], "DAYS");
  same(
    disk.reads.map((x) => x.mode),
    ["cold", "warm", "cold", "warm"],
    "READ_ORDER",
  );
  same(
    disk.reads.map((x) => x.day),
    [181, 181, 365, 365],
    "READ_DAYS",
  );
  same(june.writtenBytes + end.writtenBytes, disk.writtenBytes, "BYTES");
  same(
    disk.reads.map((x) => x.stateHash),
    [june.stateHash, june.stateHash, end.stateHash, end.stateHash],
    "READS",
  );
  same(
    disk.reads.map((x) => x.elapsedMs),
    [disk.coldOldMs, disk.warmOldMs, disk.coldLatestMs, disk.warmLatestMs],
    "TIMES",
  );
  if (disk.peakDiskBytes > profile.limits.diskMiB * 1048576) throw new Error("PILOT_DISK");
  if (disk.reads.some((x) => x.elapsedMs > profile.limits.restoreMs))
    throw new Error("PILOT_RESTORE");
}

function checkCosts(row: Entry) {
  same(
    [row.off.diagnostic, row.off.decisions, row.on.diagnostic, row.on.decisions],
    [false, 0, true, 365],
    "TRACE",
  );
  same(row.on.ms - row.off.ms, row.deltaMs, "DELTA");
  for (const a of [row.off, row.on]) {
    const cost = Object.values(a.costs).reduce((x, y) => x + y, 0);
    if (Math.abs(cost - a.ms) > 1e-6 || cost > a.wallMs) throw new Error("PILOT_COST");
  }
  const charged = row.on.ms + row.off.ms + row.storage.wallMs + row.replayMs + row.viewer.wallMs;
  if (Math.abs(row.ms - charged - row.residualMs) > 1e-6 || row.residualMs < 0)
    throw new Error("PILOT_RESIDUE");
}

function checkBoundary(
  cut: z.infer<typeof yearCut>,
  context: { pair: Pair; block: string; deaths: number },
  day: number,
) {
  const { cell } = context.pair;
  const effects = context.deaths * Math.max(0, day - profile.crisis);
  same(cut.census.block, context.block, "BLOCK");
  same(cut.census.until, 86400 * day, "DURATION");
  same(cut.next.address.instant, cut.census.until, "DRAW_TIME");
  same(cut.next.key, cell.key, "KEY");
  same(cut.census.residents.personDays, cell.population * day - effects, "PERSON_DAYS");
  same(
    cut.census.residents.count,
    cell.population - (day > profile.crisis ? context.deaths : 0),
    "PEOPLE",
  );
}

function checkPair(value: unknown, pair: Pair, expected: unknown) {
  const row = record.parse(value);
  const { cell, round, diagnosticFirst, id } = row;
  same({ cell, round, diagnosticFirst, id }, pair, "PAIR");
  same(row.proof, expected, "REFERENCE");
  const proof = proofSchema.parse(row.proof);
  same(row.replay.hash, proof.end.hash, "REPLAY");
  same(proof.end.census.residents.personDays, proof.turns, "EXPOSURE");
  const deaths = pair.cell.density === "CRISIS" ? 2 : 0;
  same([proof.deaths, proof.turns], [deaths, pair.cell.population * 365 - deaths * 245], "BALANCE");
  const context = { pair, block: proof.block, deaths };
  checkBoundary(proof.start, context, 0);
  checkBoundary(proof.june, context, profile.branch);
  checkBoundary(proof.end, context, profile.days);
  checkCosts(row);
  checkPublication(row);
  return { ...row, cell: pair.cell, proof, proofHash: hashState(row.proof) };
}
export type Measurement = ReturnType<typeof checkPair>;

function discarded(next: () => unknown, plan: ReturnType<typeof pilotPlan>) {
  const discard = z
    .object({
      source: z.literal("discard"),
      launchMs: ms,
      version: z.string(),
      discarded: z.object({ steps: z.literal(50), characters: z.literal(8) }),
    })
    .parse(next());
  for (const cell of plan.warmups) {
    const row = z
      .object({ source: z.literal("warmup"), status: z.literal("completed"), cell: z.unknown() })
      .parse(next());
    same(row.cell, cell, "WARMUP");
  }
  return discard;
}

function prefix(next: () => unknown, plan: ReturnType<typeof pilotPlan>) {
  const start = z
    .object({
      source: z.literal("design"),
      mode: z.literal("pilot"),
      at: time,
      node: z.string(),
      profile: z.unknown(),
      pilotHash: z.literal(pilotHash),
      pairs: z.unknown(),
    })
    .parse(next());
  same(start.profile, profile, "PROFILE");
  same(start.pairs, plan.pairs, "PLAN");
  const reference = new Map<number, unknown>();
  for (const cell of plan.cells) {
    const row = z
      .object({ source: z.literal("reference"), cell: z.unknown(), proof: z.unknown() })
      .parse(next());
    same(row.cell, cell, "OPENING");
    reference.set(cell.key.low, row.proof);
  }
  const discard = discarded(next, plan);
  return {
    reference,
    at: start.at,
    node: start.node,
    version: discard.version,
    launchMs: discard.launchMs,
  };
}

/** Only an exact execution of the full pilot, in its registered order, can calibrate the sheet. */
export function reconcilePilot(stream: readonly unknown[]) {
  let cursor = 0;
  const next = () => stream[cursor++];
  const plan = pilotPlan();
  const { reference, ...intro } = prefix(next, plan);
  const rows = plan.pairs.map((pair) => {
    const start = z.object({ source: z.literal("start"), id: z.string(), at: time }).parse(next());
    same(start.id, pair.id, "START");
    return checkPair(next(), pair, reference.get(pair.cell.key.low));
  });
  const end = z.object({ source: z.literal("end"), at: time }).parse(next());
  same(cursor, stream.length, "TRAILING");
  requireMeasurements(rows.map(({ id, source, status, ms }) => ({ id, source, status, ms })));
  return { ...intro, finish: end.at, rows };
}
