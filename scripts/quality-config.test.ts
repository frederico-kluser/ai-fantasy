import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

import { afterAll, describe, expect, it } from "vitest";

import browserConfig from "../playwright.config.ts";
import rootConfig from "../vitest.config.ts";

import { NEW_LINES_COVERAGE_MIN } from "./quality-gates.ts";
import { workerCount } from "./worker-count.ts";

/**
 * The quality gates are configuration; these tests pin the numbers of ADR 0018 and
 * show that the coverage command really fails below them.
 */

const repoRoot = fileURLToPath(new URL("..", import.meta.url));
const fixtureDir = join(repoRoot, "scripts", "fixtures", "coverage-below-threshold");
const coverageOut = mkdtempSync(join(tmpdir(), "ai-fantasy-coverage-"));

afterAll(() => {
  rmSync(coverageOut, { recursive: true, force: true });
});

async function importStrykerConfig(packageDir: string): Promise<unknown> {
  const url = pathToFileURL(join(repoRoot, packageDir, "stryker.config.mjs")).href;
  const module: unknown = await import(url);
  return module;
}

describe("coverage thresholds (ADR 0022)", () => {
  it("given the root Vitest config when reading the thresholds then they are 80/70 and 85/75 for the engine", () => {
    expect(rootConfig.test?.coverage?.thresholds).toEqual({
      lines: 80,
      branches: 70,
      "packages/engine/src/**": { lines: 85, branches: 75 },
    });
  });

  it("given the root Vitest config when reading the reporters then lcov and json-summary are written", () => {
    expect(rootConfig.test?.coverage?.reporter).toEqual(["text-summary", "lcov", "json-summary"]);
  });

  it("given the quality gates when reading the new lines minimum then it is 60", () => {
    expect(NEW_LINES_COVERAGE_MIN).toBe(60);
  });

  it("given coverage below the threshold when running coverage then the command fails", () => {
    const run = spawnSync(
      process.execPath,
      [
        join(repoRoot, "node_modules", "vitest", "vitest.mjs"),
        "run",
        "--root",
        fixtureDir,
        "--config",
        join(fixtureDir, "vitest.config.ts"),
      ],
      { encoding: "utf8", env: { ...process.env, FIXTURE_COVERAGE_DIR: coverageOut } },
    );

    expect({ status: run.status, output: `${run.stdout}${run.stderr}` }).toEqual({
      status: 1,
      output: expect.stringContaining("does not meet global threshold") as unknown,
    });
  });
});

describe("mutation thresholds (ADR 0022)", () => {
  it.each(["packages/engine", "packages/ai", "apps/server", "apps/web"])(
    "given the %s Stryker config when reading the break threshold then the score never fails the run",
    async (packageDir) => {
      expect(await importStrykerConfig(packageDir)).toMatchObject({
        default: { thresholds: { break: null } },
      });
    },
  );

  it.each(["packages/engine", "packages/ai", "apps/server", "apps/web"])(
    "given the %s Stryker config when reading the run options then it is incremental, per test and reuses vitest.config.ts",
    async (packageDir) => {
      expect(await importStrykerConfig(packageDir)).toMatchObject({
        default: {
          concurrency: workerCount(process.env["GITHUB_ACTIONS"]),
          testRunner: "vitest",
          coverageAnalysis: "perTest",
          incremental: true,
          vitest: { configFile: "vitest.config.ts" },
        },
      });
    },
  );

  it("given the shared Stryker config when reading what is mutated then all src code but tests is mutated", async () => {
    expect(await importStrykerConfig("apps/server")).toMatchObject({
      default: {
        mutate: ["src/**/*.{ts,tsx,mts,cts,js,jsx,mjs,cjs}", "!src/**/*.{test,spec}.*"],
      },
    });
  });
});

describe("bounded test workers", () => {
  it("given a many-core host when running the root suite then at most two workers are started", () => {
    expect(rootConfig.test?.maxWorkers).toBe(2);
  });

  it.each(["packages/engine", "packages/ai", "apps/server", "apps/web"])(
    "given a direct test in %s when bypassing the root config then worker count remains bounded",
    (dir) => {
      const path = join(repoRoot, dir, "package.json");
      const manifest: unknown = JSON.parse(readFileSync(path, "utf8"));
      expect(manifest).toMatchObject({ scripts: { test: "vitest run --maxWorkers=2" } });
    },
  );

  it("given browser tests when starting Chromium then only one worker runs", () => {
    expect(browserConfig.workers).toBe(1);
  });

  it.each([
    [undefined, 1],
    ["false", 1],
    ["true", 2],
  ] as const)(
    "given GITHUB_ACTIONS=%s when starting Stryker then use %i runners",
    (flag, count) => {
      expect(workerCount(flag)).toBe(count);
    },
  );
});
