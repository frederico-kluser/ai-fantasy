/** Manual remote collection. The provider credential stays in the isolated loopback server. */
import { randomBytes } from "node:crypto";
import { spawn } from "node:child_process";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

import { z } from "zod";

import type { FetchLike } from "@ai-fantasy/ai/openrouter";

import { SOCIAL_DECISION_PROFILE } from "../../apps/server/src/config.ts";
import type { Secret } from "../../apps/server/src/secret.ts";
import {
  startSocialEvaluation,
  type EvaluationAttempt,
} from "../../apps/server/src/social-evaluation.ts";

export const COLLECTION_DATASET = z.enum(["development", "calibration", "holdout"]);
const MODEL_URL = "https://openrouter.ai/api/v1/models?output_modalities=decisions";
const model = z.looseObject({
  id: z.literal(SOCIAL_DECISION_PROFILE.model),
  canonical_slug: z.enum(SOCIAL_DECISION_PROFILE.revisions),
  pricing: z.object({ prompt: z.string(), completion: z.string() }),
});
const catalog = z.object({ data: z.array(z.unknown()) });
const keys = z.object({
  format: z.literal("jev-config@1"),
  mode: z.literal("eval"),
  models: z.strictObject({ decision: z.tuple([z.literal(SOCIAL_DECISION_PROFILE.model)]) }),
  fit: z.literal(false),
  cases: z.array(z.unknown()),
  repeats: z.literal(2),
});
const previewSchema = z.object({
  ok: z.literal(true),
  data: z.object({
    wouldRefuse: z.array(z.unknown()).length(0),
    estimate: z.object({
      requests: z.int().positive(),
      usdHigh: z.number().nonnegative(),
      reserveUsd: z.number().nonnegative(),
    }),
  }),
});

export interface Collection {
  readonly executable: string;
  readonly folder: string;
  readonly dataset: z.output<typeof COLLECTION_DATASET>;
  readonly budgetUsd: number;
  readonly maxCalls: number;
}

/** Injectable I/O keeps contract tests independent of the remote service and the CLI. */
export interface CollectionIo {
  readonly fetchCatalog?: typeof fetch;
  readonly fetchDecision?: FetchLike;
  readonly run?: typeof tool;
}

async function pricedCatalog(fetchModel: typeof fetch) {
  const answer = await fetchModel(MODEL_URL, {
    redirect: "error",
    signal: AbortSignal.timeout(10_000),
  });
  if (!answer.ok) throw new Error("Decision catalog unavailable");
  const raw: unknown = await answer.json();
  for (const entry of catalog.parse(raw).data) {
    const checked = model.safeParse(entry);
    if (checked.success) {
      const { prompt, completion } = checked.data.pricing;
      if (!(Number(prompt) > 0 && Number(prompt) <= 1e-7 && Number(completion) === 0))
        throw new Error("Decision price changed");
      return { data: [z.json().parse(checked.data)] };
    }
  }
  throw new Error("Decision revision absent from the catalog");
}

function tool(command: string, args: readonly string[], env: NodeJS.ProcessEnv) {
  return new Promise<{ code: number; stdout: string }>((done, failed) => {
    const child = spawn(process.execPath, [command, ...args], {
      env,
      stdio: ["ignore", "pipe", "inherit"],
    });
    let stdout = "";
    child.stdout.setEncoding("utf8");
    child.stdout.on("data", (chunk: string) => {
      stdout += chunk;
    });
    child.on("error", failed);
    child.on("close", (code) => {
      done({ code: code ?? 1, stdout });
    });
  });
}

function toolEnv(url: string, token: string): NodeJS.ProcessEnv {
  return {
    PATH: process.env.PATH,
    OPENROUTER_API_KEY: token,
    OPENROUTER_BASE_URL: new URL(url).origin,
    OPENROUTER_DECISIONS_URL: url,
    PROMPT_BUILDER_DAILY_CAP_USD: "0.25",
  };
}

function commandArgs(options: Collection, config: string): string[] {
  return [
    "decisions",
    "run",
    "--data-dir",
    options.folder,
    "-c",
    config,
    "--mode",
    "eval",
    "--repeats",
    "2",
    "--budget",
    String(options.budgetUsd),
    "--strict",
  ];
}

async function runPinnedEvaluation(
  options: Collection,
  config: string,
  env: NodeJS.ProcessEnv,
  io: CollectionIo,
) {
  const command = commandArgs(options, config);
  const preview = await (io.run ?? tool)(
    options.executable,
    [...command, "--dry-run", "--json"],
    env,
  );
  await writeFile(resolve(options.folder, "preview.json"), preview.stdout, { flag: "wx" });
  const estimate = previewSchema.parse(JSON.parse(preview.stdout) as unknown).data.estimate;
  if (
    preview.code !== 0 ||
    estimate.requests !== options.maxCalls ||
    Math.max(estimate.reserveUsd, estimate.usdHigh) > options.budgetUsd
  ) {
    throw new Error("Decision preflight exceeded its profile");
  }
  const run = await (io.run ?? tool)(
    options.executable,
    [...command, "--output-format", "ndjson", "--emit-cells"],
    env,
  );
  await writeFile(resolve(options.folder, "run.ndjson"), run.stdout, { flag: "wx" });
  return run.code;
}

/** Collects an approved lot and records its ledger and evidence. */
export async function runSocialDecisionCollection(
  options: Omit<Collection, "maxCalls">,
  apiKey: Secret,
  io: CollectionIo = {},
) {
  const config = resolve("eval/social/decisions", `${options.dataset}.json`);
  const parsed: unknown = JSON.parse(await readFile(config, "utf8"));
  const spec = keys.parse(parsed);
  const maxCalls = spec.cases.length * spec.repeats;
  const publicCatalog = await pricedCatalog(io.fetchCatalog ?? fetch);
  const accessToken = `sk-or-v1-${randomBytes(32).toString("hex")}`;
  const attempts: EvaluationAttempt[] = [];
  const server = await startSocialEvaluation({
    accessToken,
    transport: { apiKey, timeoutMs: 15_000, fetch: io.fetchDecision },
    limits: { maxCalls, budgetUsd: options.budgetUsd, reserveUsd: 0.01 },
    publicCatalog,
    onAttempt: (attempt) => attempts.push(attempt),
  });
  try {
    return await runPinnedEvaluation(
      { ...options, maxCalls },
      config,
      toolEnv(server.url, accessToken),
      io,
    );
  } finally {
    await server.stop();
    const ledger = JSON.stringify(server.ledger(), null, 2) + "\n";
    const records = JSON.stringify(attempts, null, 2) + "\n";
    await writeFile(resolve(options.folder, "ledger.json"), ledger, { flag: "wx" });
    await writeFile(resolve(options.folder, "attempts.json"), records, { flag: "wx" });
  }
}
