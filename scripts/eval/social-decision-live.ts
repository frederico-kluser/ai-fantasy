/** Manual remote collection entry point. */
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { parseArgs } from "node:util";

import { z } from "zod";

import { Secret } from "../../apps/server/src/secret.ts";
import { COLLECTION_DATASET, runSocialDecisionCollection } from "./social-decision-collection.ts";

const { values } = parseArgs({
  options: {
    cli: { type: "string" },
    out: { type: "string" },
    dataset: { type: "string" },
    budget: { type: "string" },
  },
});
const secret = z.string().min(15).parse(process.env.OPENROUTER_API_KEY);
const folder = resolve(z.string().min(1).parse(values.out));
await mkdir(folder);
process.exitCode = await runSocialDecisionCollection(
  {
    executable: resolve(z.string().min(1).parse(values.cli)),
    folder,
    dataset: COLLECTION_DATASET.parse(values.dataset),
    budgetUsd: z.number().positive().max(0.25).parse(Number(values.budget)),
  },
  new Secret(secret),
);
