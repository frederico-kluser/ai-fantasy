import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { expect, it } from "vitest";

import { buildSocialPlan } from "./social-plan.ts";
import { runSocialSchedule } from "./social-schedule.ts";

const jobs = buildSocialPlan(1, 11);

it("given a fixed manifest when running pairs then every job produces one result", async () => {
  const directory = await mkdtemp(join(tmpdir(), "ai-fantasy-cohort-"));
  const result = await runSocialSchedule(jobs, { directory, workers: 2, revision: "00c1055" });
  await rm(directory, { recursive: true });
  expect(result).toHaveLength(8);
});
