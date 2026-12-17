/** Atomic artifact exchange between the worker and the consolidator. */
import { createHash, randomUUID } from "node:crypto";
import { link, readFile, unlink, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

import { z } from "zod";

import { socialJobSchema, type SocialJob } from "./social-plan.ts";
import type { SocialRun } from "./social-run.ts";

const sealedResult = z.strictObject({
  version: z.literal(1),
  job: socialJobSchema,
  contents: z.string(),
  sha256: z.string(),
});
const hex = (text: string) => createHash("sha256").update(text).digest("hex");

function resultPath(root: string, job: SocialJob): string {
  return resolve(root, `${socialJobSchema.parse(job).key}.json`);
}

function missing(error: unknown): boolean {
  return error instanceof Error && "code" in error && error.code === "ENOENT";
}

/** Accepts a completed file only when its identity and digest match the job. */
export async function readSocialOutput(root: string, job: SocialJob) {
  try {
    const raw: unknown = JSON.parse(await readFile(resultPath(root, job), "utf8"));
    const row = sealedResult.parse(raw);
    if (
      JSON.stringify(row.job) !== JSON.stringify(socialJobSchema.parse(job)) ||
      hex(row.contents) !== row.sha256
    ) {
      throw new Error(`invalid completed artifact ${job.key}`);
    }
    return row;
  } catch (error) {
    if (missing(error)) return null;
    throw error;
  }
}

/** Publishes once, or compares duplicate writers without replacing a valid file. */
export async function writeSocialOutput(root: string, run: SocialRun): Promise<void> {
  const contents = JSON.stringify(run);
  const output = JSON.stringify({ version: 1, job: run.job, contents, sha256: hex(contents) });
  const path = resultPath(root, run.job);
  const stage = `${path}.${randomUUID()}.part`;
  await writeFile(stage, output, { encoding: "utf8", flag: "wx" });
  try {
    await link(stage, path);
  } catch (error) {
    const existing = await readSocialOutput(root, run.job);
    if (existing?.contents !== contents) throw error;
  } finally {
    await unlink(stage);
  }
}
