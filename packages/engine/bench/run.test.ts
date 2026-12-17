import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterAll, describe, expect, it } from "vitest";

import { runBenchmark, writeBenchReport } from "./run.ts";

const outDir = mkdtempSync(join(tmpdir(), "ai-fantasy-bench-"));

afterAll(() => {
  rmSync(outDir, { recursive: true, force: true });
});

describe("engine benchmark (testing-strategy §11)", () => {
  it("given 8 characters when benchmarking then the step time is reported", () => {
    const file = join(outDir, "reports", "bench.md");
    const result = runBenchmark({ steps: 3, warmup: 1 });

    writeBenchReport(file, result);

    expect({ characters: result.characters, steps: result.steps }).toStrictEqual({
      characters: 8,
      steps: 3,
    });
    expect(readFileSync(file, "utf8")).toMatch(
      /Tempo médio de um passo \| \d+\.\d\d ms[\s\S]*p95 \| \d+\.\d\d ms/,
    );
  });
});
