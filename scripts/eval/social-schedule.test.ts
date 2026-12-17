import assert from "node:assert/strict";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { expect, it, onTestFinished } from "vitest";

import { buildSocialPlan } from "./social-plan.ts";
import { runSocialPair } from "./social-run.ts";
import { runSocialSchedule } from "./social-schedule.ts";

const jobs = buildSocialPlan(1, 11);

it("given a reunion pair when changing the interval then both sides share the original first slice", () => {
  const job = jobs.find(({ family }) => family === "S02");
  assert(job !== undefined, "expected the reunion pair");
  const run = runSocialPair(job);
  expect(run.a[0]).toEqual(run.b[0]);
});

it("given a fixed manifest when running pairs then every job produces one result", async () => {
  const directory = await mkdtemp(join(tmpdir(), "ai-fantasy-cohort-"));
  onTestFinished(() => rm(directory, { recursive: true }));
  const result = await runSocialSchedule(jobs, { directory, workers: 2, revision: "00c1055" });
  expect(result).toHaveLength(8);
});

it("given the same cases when changing worker count then canonical results and order match", async () => {
  const directory = await mkdtemp(join(tmpdir(), "ai-fantasy-cohort-"));
  onTestFinished(() => rm(directory, { recursive: true }));
  const plan = jobs.slice(0, 2);
  const serial = await runSocialSchedule(plan, {
    directory: join(directory, "serial"),
    workers: 1,
    revision: "00c1055",
  });
  const parallel = await runSocialSchedule([...plan].reverse(), {
    directory: join(directory, "parallel"),
    workers: 2,
    revision: "00c1055",
  });
  expect(parallel).toEqual(serial);
});

it("given completed artifacts when repeating a job then consolidation returns the original bytes", async () => {
  const directory = await mkdtemp(join(tmpdir(), "ai-fantasy-cohort-"));
  onTestFinished(() => rm(directory, { recursive: true }));
  const plan = jobs.slice(0, 1);
  const settings = { directory, workers: 1, revision: "00c1055" };
  const result = await runSocialSchedule(plan, settings);
  expect(await runSocialSchedule(plan, settings)).toEqual(result);
});
