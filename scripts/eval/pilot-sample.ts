/** A paired attempt. Every cap applies to the full pair as well as to individual years. */
import { isDeepStrictEqual } from "node:util";
import type { Browser } from "@playwright/test";
import { inspectPilot } from "./pilot-browser.ts";
import { classifyPilotFailure, failureReason } from "./pilot-interrupt.ts";
import { profile, type Cell, type Pair } from "./pilot-plan.ts";
import { measurePilotStorage, type PilotStorageMetrics } from "./pilot-storage.ts";
import { peakMiB } from "./pilot-storage-contract.ts";
import { advancePilot, replayPilot, type AnnualSample, type Watch } from "./pilot-year.ts";

type Proof = AnnualSample["proof"];
const time = () => performance.now();
const rss = () => process.memoryUsage.rss() / 1048576;

function checkStorage(storage: PilotStorageMetrics) {
  const { limits } = profile;
  if (storage.peakDiskBytes > limits.diskMiB * 1048576) throw new Error("censored-disk");
  if (storage.reads.some((row) => row.elapsedMs > limits.restoreMs))
    throw new Error("censored-deadline");
}

function supervise() {
  const start = time();
  const cpu = process.cpuUsage();
  let day = 0;
  function check(storage?: PilotStorageMetrics) {
    const { limits } = profile;
    const { user, system } = process.cpuUsage(cpu);
    const cpuMs = (user + system) / 1000 + (storage?.readerCpuMs ?? 0);
    const peak = Math.max(peakMiB(), storage?.peakMiB ?? 0);
    const ms = time() - start;
    if (ms > limits.wallMs || cpuMs > limits.cpuMs) throw new Error("censored-deadline");
    if (peak > limits.memoryMiB) throw new Error("censored-memory");
    if (storage) checkStorage(storage);
    return { ms, cpuMs, peak, day };
  }
  const watch: Watch = {
    time,
    guard: (state) => {
      check();
      day = state.day;
    },
  };
  return { watch, check, progress: () => ({ day, ms: time() - start, peak: peakMiB() }) };
}
type Limit = ReturnType<typeof supervise>;

function timed(cell: Cell, diagnostic: boolean, reference: Proof, limit: Limit) {
  const before = rss();
  const start = time();
  const sample = advancePilot(cell, diagnostic, limit.watch);
  const wallMs = time() - start;
  const after = rss();
  const { costs, juneCosts, proof, trace, decisions } = sample;
  if (!isDeepStrictEqual(reference, proof)) throw new Error("REFERENCE");
  const ms = Object.values(costs).reduce((a, b) => a + b, 0);
  const metrics = {
    diagnostic,
    wallMs,
    ms,
    before,
    after,
    deltaMiB: after - before,
    peak: peakMiB(),
    trace,
    decisions,
    costs,
    juneCosts,
    perEventUs: (ms * 1000) / proof.operations,
    perPersonDayUs: (ms * 1000) / proof.turns,
  };
  return { sample, metrics };
}

function compare(pair: Pair, reference: Proof, limit: Limit) {
  const { cell, diagnosticFirst } = pair;
  const first = timed(cell, diagnosticFirst, reference, limit);
  const second = timed(cell, !diagnosticFirst, reference, limit);
  if (!isDeepStrictEqual(first.sample.frames, second.sample.frames)) throw new Error("TRAJECTORY");
  const [plain, observed] = diagnosticFirst
    ? ([second, first] as const)
    : ([first, second] as const);
  const off = plain.metrics,
    on = observed.metrics;
  const deltaMs = on.ms - off.ms;
  return { sample: plain.sample, off, on, deltaMs, deltaMiB: on.deltaMiB - off.deltaMiB };
}

async function collect(browser: Browser, pair: Pair, reference: Proof, limit: Limit) {
  const { sample, ...comparison } = compare(pair, reference, limit);
  const { metrics: storage, restored } = await measurePilotStorage(sample.frames);
  limit.check(storage);
  const start = time();
  const replay = replayPilot(sample, restored, limit.watch);
  const replayMs = time() - start;
  const viewer = await inspectPilot(browser, sample);
  const consumption = limit.check(storage);
  const { off, on } = comparison;
  const accounted = off.ms + on.ms + storage.wallMs + replayMs + viewer.wallMs;
  const residualMs = consumption.ms - accounted;
  return {
    ...pair,
    ...consumption,
    ...comparison,
    proof: sample.proof,
    storage,
    replay,
    replayMs,
    viewer,
    residualMs,
  };
}

/** Report the last closed day and retain the original cause before terminating a failed run. */
export async function samplePair(
  browser: Browser,
  pair: Pair,
  reference: Proof,
  source: "warmup" | "pilot" | "control",
) {
  const limit = supervise();
  try {
    const result = await collect(browser, pair, reference, limit);
    return { ...result, status: "completed" as const, source };
  } catch (error) {
    const reason = failureReason(error);
    const status = classifyPilotFailure(error);
    process.stdout.write(
      JSON.stringify({ ...pair, source, status, reason, ...limit.progress() }) + "\n",
    );
    throw error;
  }
}
