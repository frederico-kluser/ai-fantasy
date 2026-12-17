/** Measures the same reference scene as the command-line report, through the local server. */
import { err, ok, type Result } from "@ai-fantasy/engine";
import { z } from "zod";

const sample = z.strictObject({
  characters: z.literal(8),
  steps: z.int().positive(),
  meanMs: z.number().nonnegative(),
  p95Ms: z.number().nonnegative(),
});

/** A measurement of the standard eight-character scene. */
export type Benchmark = z.infer<typeof sample>;

const BENCHMARK_ERROR =
  "Erro: a medição do motor falhou — Solução: confira o servidor local e tente novamente.";

/** Requests a fresh sample. The server runs it without calling the models. */
export async function measureBenchmark(): Promise<Result<Benchmark, string>> {
  try {
    const response = await fetch("/api/evaluation/benchmark", { method: "POST" });
    if (!response.ok) return err(BENCHMARK_ERROR);
    const parsed = sample.safeParse(await response.json());
    return parsed.success ? ok(parsed.data) : err(BENCHMARK_ERROR);
  } catch {
    return err(BENCHMARK_ERROR);
  }
}
