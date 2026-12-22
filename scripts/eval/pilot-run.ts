/** Manual offline benchmark. JSONL is private. Keep the stream on disk even on failure. */
import { z } from "zod";
import { runBenchmark } from "../../packages/engine/bench/run.ts";
import { startViewer } from "./pilot-browser.ts";
import { pilotPlan, pilotHash, profile, type Cell, type Pair } from "./pilot-plan.ts";
import { samplePair } from "./pilot-sample.ts";
import { advancePilot } from "./pilot-year.ts";

function emit(data: unknown) {
  process.stdout.write(JSON.stringify(data) + "\n");
}

function excluded(cell: Cell): Pair {
  return { id: `X${cell.key.low}`, round: 0, cell, diagnosticFirst: false };
}

function references(cells: Cell[]) {
  return new Map(
    cells.map((cell) => {
      const { proof } = advancePilot(cell, false);
      emit({ source: "reference", cell, proof });
      return [cell.key.low, proof];
    }),
  );
}

async function run(mode: "control" | "pilot") {
  const plan = pilotPlan();
  const development: Cell = { population: 300, density: "FAIR", key: { low: 2242, high: 1 } };
  const live = mode === "pilot";
  const cells = live ? plan.cells : [development];
  const pairs = live ? plan.pairs : [excluded(development)];
  emit({
    source: "design",
    mode,
    pilotHash,
    profile,
    pairs,
    at: new Date().toISOString(),
    node: process.version,
  });
  const reference = references(cells);
  const discarded = runBenchmark({ steps: 50, warmup: 0 });
  const { browser, launchMs, version } = await startViewer();
  try {
    emit({ source: "discard", discarded, launchMs, version });
    if (live) {
      for (const cell of plan.warmups) {
        const { proof } = advancePilot(cell, false);
        emit(await samplePair(browser, excluded(cell), proof, "warmup"));
      }
    }
    for (const pair of pairs) {
      const proof = reference.get(pair.cell.key.low);
      if (!proof) throw new Error("MISSING_REFERENCE");
      emit({ source: "start", id: pair.id, at: new Date().toISOString() });
      emit(await samplePair(browser, pair, proof, mode));
    }
    emit({ source: "end", at: new Date().toISOString() });
  } finally {
    await browser.close();
  }
}
if (import.meta.main) await run(z.enum(["control", "pilot"]).parse(process.argv[2]));
