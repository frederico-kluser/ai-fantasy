// @ts-check
/**
 * Shared Stryker settings (ADR 0018, testing-strategy §12). Every workspace package
 * has a `stryker.config.mjs` that spreads this object and runs from the package
 * directory, reusing the package's `vitest.config.ts`.
 *
 * Mutated: every code file under `src/` except tests (`index.ts` included: a pure
 * re-export has no mutants, and excluding it would hide any code put there).
 * scripts/mutation-changed.ts lists what never goes through mutation.
 */

import { env } from "node:process";

import { workerCount } from "./scripts/worker-count.ts";

/** @type {import("@stryker-mutator/api/core").PartialStrykerOptions} */
export const strykerBase = {
  concurrency: workerCount(env["GITHUB_ACTIONS"]),
  testRunner: "vitest",
  plugins: ["@stryker-mutator/vitest-runner"],
  vitest: { configFile: "vitest.config.ts" },
  coverageAnalysis: "perTest",
  incremental: true,
  incrementalFile: "reports/stryker-incremental.json",
  mutate: ["src/**/*.{ts,tsx,mts,cts,js,jsx,mjs,cjs}", "!src/**/*.{test,spec}.*"],
  ignorePatterns: ["dist", "coverage", "e2e", "bench", ".vitest", "test-results"],
  reporters: ["clear-text", "progress", "html", "json"],
  htmlReporter: { fileName: "reports/mutation/index.html" },
  jsonReporter: { fileName: "reports/mutation/mutation.json" },
  tempDirName: ".stryker-tmp",
  cleanTempDir: "always",
  // Lean-test round (D-32, ADR 0022): the score is a report, never a gate.
  thresholds: { high: 80, low: 60, break: null },
};
