/** Reads only development and calibration for the frozen comparison. */
import { readFile } from "node:fs/promises";

import { z } from "zod";

import { compareSocialRoutes } from "./compare-social-routing.ts";
import { SOCIAL_ATTITUDES, SOCIAL_ROUTING_VERSION } from "./social-routing.ts";

const attitude = z.enum(SOCIAL_ATTITUDES);
const probability = z.number().min(0).max(1);
const cases = z.object({
  cases: z
    .array(
      z.object({
        id: z.string().regex(/^S0[1-8]-[dc]\d{2}$/u),
        state: z.object({ trecho: z.string() }),
        expected: z.object({ atitude: attitude, limite_explicito: z.boolean() }),
      }),
    )
    .min(1),
});
const reference = z.object({
  dataset: z.literal("calibration"),
  cells: z.array(
    z.object({
      caseId: z.string(),
      rep: z.union([z.literal(0), z.literal(1)]),
      status: z.literal("ok"),
      costUsd: z.number().nonnegative(),
      inputTokens: z.int().nonnegative(),
      answers: z.object({
        atitude: z.object({
          choice: attitude,
          probabilities: z.record(attitude, probability).optional(),
        }),
        limite_explicito: z.object({ noul: probability }),
      }),
    }),
  ),
});

const directory = new URL("../../eval/social/decisions/", import.meta.url);
async function readArtifact(name: string): Promise<unknown> {
  return JSON.parse(await readFile(new URL(name, directory), "utf8")) as unknown;
}

const [development, calibration, decisions] = await Promise.all([
  readArtifact("development.json"),
  readArtifact("calibration.json"),
  readArtifact("reference/calibration.json"),
]);
const result = compareSocialRoutes(
  cases.parse(development).cases,
  cases.parse(calibration).cases,
  reference.parse(decisions).cells,
);
process.stdout.write(
  JSON.stringify({ version: SOCIAL_ROUTING_VERSION, ...result }, null, 2) + "\n",
);
