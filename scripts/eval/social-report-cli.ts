/** Reads a sealed cohort and writes the reproducible Markdown summary. */
import { readFile } from "node:fs/promises";
import { parseArgs } from "node:util";

import { z } from "zod";

import { readSocialOutput } from "./social-artifacts.ts";
import { socialBaseline } from "./social-baseline.ts";
import { socialJobSchema } from "./social-plan.ts";

const manifest = z.object({
  pairs: z.int().positive(),
  artifacts: z.array(z.object({ job: socialJobSchema, sha256: z.string() })),
});

async function collect(folder: string, filename: string) {
  const data: unknown = JSON.parse(await readFile(filename, "utf8"));
  const { artifacts, pairs } = manifest.parse(data);
  if (artifacts.length !== pairs) throw new Error("baseline manifest is incomplete");
  return Promise.all(
    artifacts.map(async ({ job, sha256 }) => {
      const row = await readSocialOutput(folder, job);
      if (row === null || row.sha256 !== sha256)
        throw new Error(`invalid baseline artifact ${job.key}`);
      return JSON.parse(row.contents) as unknown;
    }),
  );
}

const { values } = parseArgs({
  options: { folder: { type: "string" }, manifest: { type: "string" } },
});
process.stdout.write(socialBaseline(await collect(values.folder ?? "", values.manifest ?? "")));
