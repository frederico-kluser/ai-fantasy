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
    "preflight-only": { type: "boolean" },
  },
});
const raw = process.env.OPENROUTER_API_KEY ?? "";
const token = z
  .string()
  .trim()
  .regex(/^sk-or-v1-[A-Za-z0-9]+$/)
  .parse(raw);

if (values["preflight-only"]) {
  const response = await fetch("https://openrouter.ai/api/v1/key", {
    headers: { authorization: `Bearer ${token}` },
    redirect: "error",
    signal: AbortSignal.timeout(15_000),
  });
  await response.body?.cancel();
  process.stdout.write(
    `Authorization status: ${String(response.status)}. Outer whitespace normalized: ${String(raw !== token)}.\n`,
  );
  process.exitCode = response.ok ? 0 : 5;
} else {
  const folder = resolve(z.string().min(1).parse(values.out));
  await mkdir(folder);
  process.exitCode = await runSocialDecisionCollection(
    {
      executable: resolve(z.string().min(1).parse(values.cli)),
      folder,
      dataset: COLLECTION_DATASET.parse(values.dataset),
      budgetUsd: z.number().positive().max(0.25).parse(Number(values.budget)),
    },
    new Secret(token),
  );
}
