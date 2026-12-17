/** Supervisor for isolated workers and reproducible ordered consolidation. */
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { Worker } from "node:worker_threads";

import { z } from "zod";

import { readSocialOutput } from "./social-artifacts.ts";
import { socialPlanSchema, type SocialJob } from "./social-plan.ts";

export interface SocialSchedule {
  readonly directory: string;
  readonly revision: string;
  readonly workers: number;
}

const workerCount = z.int().min(1).max(2);
const revisionHash = z.string().regex(/^[0-9a-f]{7,40}$/u);

function assign(jobs: readonly SocialJob[], workers: number): SocialJob[][] {
  const grouped = Map.groupBy(jobs, (_, index) => index % workers);
  return [...grouped.values()];
}

function runWorker(directory: string, jobs: readonly SocialJob[]): Promise<void> {
  return new Promise((done, failed) => {
    const child = new Worker(new URL("./social-worker.ts", import.meta.url), {
      workerData: { directory, jobs },
    });
    child.on("error", failed);
    child.on("exit", (code) => {
      if (code === 0) {
        done();
      } else {
        failed(new Error(`simulation worker exited with code ${String(code)}`));
      }
    });
  });
}

/** Runs each key once for the revision. Incomplete or conflicting artifacts fail explicitly. */
export async function runSocialSchedule(jobs: readonly SocialJob[], options: SocialSchedule) {
  const ordered = socialPlanSchema
    .parse(jobs)
    .sort((a, b) => (a.key < b.key ? -1 : a.key > b.key ? 1 : 0));
  const directory = resolve(options.directory, revisionHash.parse(options.revision));
  const workers = workerCount.parse(options.workers);
  await mkdir(directory, { recursive: true });
  const started = assign(ordered, workers).map((part) => runWorker(directory, part));
  const outcomes = await Promise.allSettled(started);
  const failures = outcomes.flatMap((result) =>
    result.status === "rejected" ? [String(result.reason)] : [],
  );
  if (failures.length > 0) {
    throw new Error(`social work incomplete: ${failures.join(" | ")}`);
  }
  const rows = await Promise.all(ordered.map((job) => readSocialOutput(directory, job)));
  return rows.map((row, index) => {
    if (row === null) throw new Error(`a completed worker did not deliver job ${index + 1}`);
    return row;
  });
}
