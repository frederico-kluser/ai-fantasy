/** Batch entry point for the remote autonomous simulation evaluator. */
import { parseArgs } from "node:util";

import { buildSocialPlan } from "./social-plan.ts";
import { runSocialSchedule } from "./social-schedule.ts";

const { values } = parseArgs({
  options: {
    revision: { type: "string" },
    out: { type: "string", default: "data/social" },
    seeds: { type: "string", default: "5" },
    workers: { type: "string", default: "2" },
  },
});

const rows = await runSocialSchedule(buildSocialPlan(Number(values.seeds), 11), {
  directory: values.out,
  revision: values.revision ?? "",
  workers: Number(values.workers),
});
process.stdout.write(
  JSON.stringify(
    {
      pairs: rows.length,
      artifacts: rows.map(({ job, sha256 }) => ({ key: job.key, job, sha256 })),
    },
    null,
    2,
  ) + "\n",
);
