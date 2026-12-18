import assert from "node:assert/strict";
import { Buffer } from "node:buffer";
import { performance } from "node:perf_hooks";
import process from "node:process";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const comparison = [
  { version: "reference", root: process.argv[2] },
  { version: "composed", root: process.argv[3] },
];
const repetitions = 5;
const steps = 200;
const warmup = 50;

async function load(target) {
  const project = resolve(target.root);
  const imports = {
    bench: "packages/engine/bench/run.ts",
    loader: "packages/engine/src/presets/load.ts",
    create: "packages/engine/src/scene/create.ts",
    step: "packages/engine/src/scene/step.ts",
    state: "packages/engine/src/scene/state.ts",
    session: "packages/engine/src/session/index.ts",
    meta: "packages/engine/src/meta.ts",
  };
  const modules = Object.fromEntries(
    await Promise.all(
      Object.entries(imports).map(async ([name, file]) => [
        name,
        await import(pathToFileURL(resolve(project, file)).href),
      ]),
    ),
  );
  const presets = modules.loader.loadPresets();
  assert(presets.ok, "cannot load the fixed benchmark presets");
  function open(seed) {
    const scene = modules.create.createScene(presets.value, modules.bench.standardSetup(seed));
    assert(scene.ok, "cannot open the fixed benchmark scene");
    return scene.value.state;
  }
  return { target, open, modules, presets: presets.value };
}

function measure(loaded, traced, seed, count, requireEight) {
  const { open, modules } = loaded;
  let scene = open(seed);
  const advance = traced ? modules.step.stepWithTrace : modules.step.step;
  const times = [];
  let minimumPresent = scene.characters.length;
  let resets = 0;
  for (let index = 0; index < count; index += 1) {
    minimumPresent = Math.min(minimumPresent, scene.characters.length);
    const start = performance.now();
    const step = advance(scene);
    times.push(performance.now() - start);
    assert(step.ok, "the autonomous benchmark state must allow its next step");
    const result = traced ? step.value.result : step.value;
    if (result.ended || (requireEight && result.state.characters.length < 8)) {
      resets += 1;
      scene = open(seed + resets * Number(requireEight));
    } else {
      scene = result.state;
    }
  }
  return { times, minimumPresent, resets };
}

function report(loaded, traced, trial, requireEight) {
  measure(loaded, traced, 1, warmup, requireEight);
  const { times, minimumPresent, resets } = measure(loaded, traced, 202, steps, requireEight);
  assert(!requireEight || minimumPresent === 8, "the fixed-cast trials require eight present");
  const ordered = times.toSorted((left, right) => left - right);
  return {
    version: loaded.target.version,
    engine: loaded.modules.meta.ENGINE_VERSION,
    trial,
    trace: traced,
    steps,
    warmup,
    initialCharacters: 8,
    requireEight,
    minimumPresent,
    resets,
    meanMs: times.reduce((sum, time) => sum + time, 0) / times.length,
    p95Ms: ordered[Math.ceil(ordered.length * 0.95) - 1],
    node: process.version,
  };
}

function castSetup(modules, count) {
  const base = modules.bench.standardSetup(202);
  return {
    ...base,
    cast: {
      ...base.cast,
      characters: base.cast.characters.slice(0, count),
      bonds: base.cast.bonds.filter(({ a, b }) => a < count && b < count),
    },
  };
}

function verifiedHash(modules, presets, session) {
  const rec = modules.session.replay(presets, session.log);
  assert(rec.ok, "failed to replay the long autonomous slice");
  const finalHash = modules.state.sceneHash(session.state);
  assert.equal(modules.state.sceneHash(rec.value.state), finalHash);
  return finalHash;
}

function observedLongStep(next, start, diagnosticBytes) {
  const { session } = next.value;
  return {
    step: session.steps,
    tick: session.state.tick,
    elapsedMs: performance.now() - start,
    diagnosticBytes,
  };
}

function longSlice(loaded, count) {
  const { modules, presets } = loaded;
  const { startSession, advanceObservedSession } = modules.session;
  const opened = startSession(presets, castSetup(modules, count));
  assert(opened.ok, "cannot open the long autonomous slice");
  let session = opened.value;
  let diagnosticBytes = 0;
  let peakHeap = process.memoryUsage().heapUsed;
  const checkpoints = [];
  const endAt = 600;
  const start = performance.now();
  for (let index = 0; index < endAt && session.state.ended === null; index += 1) {
    const next = advanceObservedSession(session, null);
    assert(next.ok && next.value.result.awaiting === null, "invalid autonomous step");
    diagnosticBytes += Buffer.byteLength(JSON.stringify(next.value.trace));
    session = next.value.session;
    if (session.steps % 50 === 0) {
      peakHeap = Math.max(peakHeap, process.memoryUsage().heapUsed);
      checkpoints.push(observedLongStep(next, start, diagnosticBytes));
    }
  }
  const durationMs = performance.now() - start;
  const heapBeforeReplay = Math.max(peakHeap, process.memoryUsage().heapUsed);
  const finalHash = verifiedHash(modules, presets, session);
  return {
    version: loaded.target.version,
    engine: modules.meta.ENGINE_VERSION,
    count,
    case: { castSeed: 101, sceneSeed: 202 },
    steps: session.steps,
    stop: session.state.ended ?? "CUT",
    finalHash,
    durationMs,
    logBytes: Buffer.byteLength(JSON.stringify(session.log)),
    diagnosticBytes,
    peakHeap: heapBeforeReplay,
    checkpoints,
  };
}

const engines = await Promise.all(comparison.map(load));
const modes = engines.flatMap((loaded) =>
  [false, true].flatMap((requireEight) =>
    [false, true].map((trace) => ({ loaded, trace, requireEight })),
  ),
);
const rows = [];
for (let trial = 1; trial <= repetitions; trial += 1) {
  const order = trial % 2 === 0 ? modes.toReversed() : modes;
  for (const { loaded, trace, requireEight } of order) {
    rows.push(report(loaded, trace, trial, requireEight));
  }
}
const long = engines.flatMap((loaded) => [2, 4, 8].map((count) => longSlice(loaded, count)));
process.stdout.write(JSON.stringify({ performance: rows, long }, null, 2) + "\n");
