/**
 * Engine benchmark (testing-strategy §11): the standard scene of 8 characters
 * in the social interior, with fixed seeds and no input, stepped from tick 0;
 * it reports the mean and the p95 of the time of one step, in Node. The budget
 * is 16 ms on the development machine (evaluation.md); in CI the limit is
 * lenient, so a slow runner does not fail: only a mean above it does.
 *
 * Usage: `npm run bench` (writes `reports/bench.md` under the current directory
 * and exits with 1 when the mean passes the CI limit).
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";

import type { Presets } from "../src/presets/catalogs.ts";
import { loadPresets } from "../src/presets/load.ts";
import { createScene } from "../src/scene/create.ts";
import type { SceneState } from "../src/scene/state.ts";
import { step } from "../src/scene/step.ts";

/** The budget of one step with 8 characters on the development machine (evaluation.md). */
export const BUDGET_MS = 16;

/** The lenient limit of the CI for the mean (testing-strategy §11): ten times the budget. */
export const CI_LIMIT_MS = 160;

/** How much the benchmark runs. */
export interface BenchOptions {
  /** Steps measured, from tick 0 of the standard scene. */
  readonly steps: number;
  /** Steps run before, on another seed, so the measure starts with the code already compiled. */
  readonly warmup: number;
}

/** The standard run of `npm run bench`. */
export const STANDARD_RUN: BenchOptions = { steps: 200, warmup: 50 };

/** What the benchmark measured. */
export interface BenchResult {
  readonly steps: number;
  readonly warmup: number;
  readonly characters: number;
  /** Characters still in the scene after the last step measured. */
  readonly present: number;
  readonly meanMs: number;
  readonly p95Ms: number;
  readonly maxMs: number;
  readonly node: string;
}

const ARCHETYPES = [
  "protector",
  "bohemian",
  "merchant",
  "scholar",
  "caretaker",
  "rebel",
  "elder",
  "trickster",
];

/** The standard scene: 8 characters, some bonded, in the social interior at 20:00. */
export function standardSetup(sceneSeed: number): Record<string, unknown> {
  return {
    seeds: { castSeed: 101, sceneSeed },
    cast: {
      characters: ARCHETYPES.map((archetype) => ({ archetype, identity: { name: archetype } })),
      bonds: [
        { a: 0, b: 1, archetype: "old_friends" },
        { a: 1, b: 2, archetype: "acquaintances" },
        { a: 2, b: 3, archetype: "rivals" },
        { a: 4, b: 5, archetype: "parent_child" },
        { a: 6, b: 7, archetype: "siblings" },
      ],
    },
    place: "social_interior",
    weather: "clear",
    startMinute: 1200,
  };
}

function openScene(presets: Presets, sceneSeed: number): SceneState {
  const created = createScene(presets, standardSetup(sceneSeed));
  if (!created.ok) {
    throw new Error(`the standard scene does not open: ${JSON.stringify(created.error)}`);
  }
  return created.value.state;
}

/** Steps the scene `count` times without input (a slice that ends opens again), timing each step. */
function timeSteps(presets: Presets, sceneSeed: number, count: number) {
  let state = openScene(presets, sceneSeed);
  const times: number[] = [];
  for (let index = 0; index < count; index += 1) {
    const start = performance.now();
    const result = step(state);
    times.push(performance.now() - start);
    if (!result.ok) {
      throw new Error(`the standard scene refused a step: ${JSON.stringify(result.error)}`);
    }
    state = result.value.ended ? openScene(presets, sceneSeed) : result.value.state;
  }
  return { times, present: state.characters.length };
}

/** The value at rank ⌈95% of n⌉ of the sorted times (the nearest-rank p95). */
function p95Of(times: readonly number[]): number {
  const sorted = [...times].sort((a, b) => a - b);
  return sorted[Math.max(0, Math.ceil(sorted.length * 0.95) - 1)] ?? 0;
}

/** Runs the benchmark: a warm-up on another seed, then the steps measured. */
export function runBenchmark(options: BenchOptions = STANDARD_RUN): BenchResult {
  const loaded = loadPresets();
  if (!loaded.ok) {
    throw new Error(`the presets do not load: ${JSON.stringify(loaded.error)}`);
  }
  timeSteps(loaded.value, 1, options.warmup);
  const { times, present } = timeSteps(loaded.value, 202, options.steps);
  const total = times.reduce((sum, time) => sum + time, 0);
  return {
    steps: options.steps,
    warmup: options.warmup,
    characters: ARCHETYPES.length,
    present,
    meanMs: total / Math.max(1, times.length),
    p95Ms: p95Of(times),
    maxMs: Math.max(0, ...times),
    node: process.version,
  };
}

/** Whether the mean is within the lenient limit of the CI. */
export function withinCiLimit(result: BenchResult): boolean {
  return result.meanMs <= CI_LIMIT_MS;
}

function ms(value: number): string {
  return `${value.toFixed(2)} ms`;
}

/** The report of a run, in Markdown. */
export function formatBenchReport(result: BenchResult): string {
  const verdict = withinCiLimit(result)
    ? `dentro do limite do CI (média até ${String(CI_LIMIT_MS)} ms)`
    : `**acima do limite do CI** (média até ${String(CI_LIMIT_MS)} ms)`;
  const budget = result.meanMs <= BUDGET_MS ? "dentro do orçamento" : "acima do orçamento";
  return `# Benchmark do motor

Cena padrão: ${String(result.characters)} personagens no interior social, seeds fixas, sem
entradas, a partir do tick 0 (testing-strategy §11).

| Medida | Valor |
| --- | --- |
| Passos medidos | ${String(result.steps)} (depois de ${String(result.warmup)} de aquecimento) |
| Tempo médio de um passo | ${ms(result.meanMs)} |
| p95 | ${ms(result.p95Ms)} |
| Máximo | ${ms(result.maxMs)} |
| Personagens na cena no fim | ${String(result.present)} de ${String(result.characters)} |
| Orçamento na máquina de desenvolvimento | ${String(BUDGET_MS)} ms (média ${budget}) |
| Node | ${result.node} |

Resultado: ${verdict}.
`;
}

/** Writes the report of a run to `file`, creating its folder. */
export function writeBenchReport(file: string, result: BenchResult): void {
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, formatBenchReport(result), "utf8");
}

/* v8 ignore start -- @preserve: process entry point, run by `npm run bench` */
if (import.meta.main) {
  const result = runBenchmark();
  writeBenchReport(resolve("reports", "bench.md"), result);
  console.log(
    `bench: mean ${ms(result.meanMs)}, p95 ${ms(result.p95Ms)} (${String(result.steps)} steps)`,
  );
  process.exitCode = withinCiLimit(result) ? 0 : 1;
}
/* v8 ignore stop -- @preserve */
