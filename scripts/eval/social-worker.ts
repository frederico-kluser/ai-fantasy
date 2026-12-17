/** Worker entry point. Each child receives a validated, disjoint part of the plan. */
import { parentPort, workerData } from "node:worker_threads";

import { loadPresets } from "@ai-fantasy/engine";
import { z } from "zod";

import { valueOf } from "./run.ts";
import { readSocialOutput, writeSocialOutput } from "./social-artifacts.ts";
import { socialPlanSchema } from "./social-plan.ts";
import { runSocialPair } from "./social-run.ts";

const config = z.strictObject({ directory: z.string().min(1), jobs: socialPlanSchema });
const input = config.parse(workerData as unknown);
const presets = valueOf(loadPresets(), "social worker presets");

const failures: string[] = [];
for (const job of input.jobs) {
  try {
    const existing = await readSocialOutput(input.directory, job);
    if (existing === null) {
      await writeSocialOutput(input.directory, runSocialPair(job, presets));
    }
  } catch (error) {
    failures.push(`${job.key} ${String(error)}`);
  }
}

parentPort?.close();
if (failures.length > 0) {
  throw new Error(failures.join("\n"));
}
