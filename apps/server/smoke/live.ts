/**
 * `npm run smoke:live`: the manual live test of the SOM (ai-integration §8,
 * testing-strategy §3). It never runs in the CI: it needs OPENROUTER_API_KEY
 * (from the environment or the `.env` of the repository) and spends real money,
 * a small fraction of a cent per call.
 *
 * It reads 5 real player lines in Portuguese through the decisions adapter,
 * once with the English instructions of the production prompts and once with
 * the same instructions in Portuguese, and prints a Markdown report: what was
 * read, the confidence, the time and the cost of each call, the hits against
 * what a careful reader takes each line as, and whether the distributions came
 * partial (build log, decision 9). With `--record` it also writes each exchange
 * (request and response bodies; never the key, never a header) to
 * `packages/ai/test/recordings/`, the fixtures of the contract test.
 *
 * Usage: `npm run smoke:live` or `npm run smoke:live -- --record`.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { smokeText } from "./text.ts";

import {
  readPlayerLine,
  type DecisionCall,
  type ModelCallRecord,
  type PlayerLineFailure,
  type PlayerReading,
  type SystemOnePort,
} from "@ai-fantasy/ai";
import { createDecisionsClient, type ApiKey } from "@ai-fantasy/ai/openrouter";
import { loadPresets, type Presets } from "@ai-fantasy/engine";

import { loadConfig, type ServerConfig } from "../src/config.ts";
import { loadEnvFileIfPresent } from "../src/env.ts";
import { repositoryPaths } from "../src/paths.ts";
import { LINES, portugueseCall, SCENE, type SmokeLine } from "./lines.ts";
import { distributionReport } from "./report.ts";

/** The languages of the instructions, compared on the same lines. */
type Language = "en" | "pt";

/** One line read in one language. */
export interface Outcome {
  readonly index: number;
  readonly language: Language;
  readonly line: SmokeLine;
  readonly record: ModelCallRecord | undefined;
  readonly reading: PlayerReading | undefined;
  readonly failure: PlayerLineFailure | undefined;
}

interface Setup {
  readonly config: ServerConfig;
  readonly apiKey: ApiKey;
  readonly presets: Presets;
  readonly root: string;
}

/** The same port, asking the questions in Portuguese. */
function translated(port: SystemOnePort): SystemOnePort {
  return { decide: (call: DecisionCall) => port.decide(portugueseCall(call)) };
}

async function readOne(
  setup: Setup,
  line: SmokeLine,
  index: number,
  language: Language,
): Promise<Outcome> {
  const records: ModelCallRecord[] = [];
  const client = createDecisionsClient({
    apiKey: setup.apiKey,
    model: setup.config.systemOneModel,
    timeoutMs: setup.config.aiTimeoutMs,
    onRecord: (record) => records.push(record),
  });
  const port = language === "pt" ? translated(client) : client;
  const result = await readPlayerLine(port, { ...SCENE, line: line.line }, setup.presets);
  const [record] = records;
  return result.ok
    ? { index, language, line, record, reading: result.value.reading, failure: undefined }
    : { index, language, line, record, reading: undefined, failure: result.error };
}

function choiceOf(reading: PlayerReading, id: string): string {
  const answer = reading.answers[id];
  if (answer?.type !== "choice") {
    return "—";
  }
  return `${answer.choice} ${(answer.top / 10_000).toFixed(2)}`;
}

function lieOf(reading: PlayerReading): string {
  const isFalse = reading.answers["isFalse"];
  const yes = isFalse?.type === "noul" && isFalse.yes;
  return yes ? `sim, culpa ${choiceOf(reading, "blamed")}` : "não";
}

function money(record: ModelCallRecord | undefined): string {
  return record?.costUsd === null || record?.costUsd === undefined
    ? "—"
    : record.costUsd.toFixed(6);
}

function row(outcome: Outcome): string {
  const { reading, record } = outcome;
  const head = `| ${String(outcome.index + 1)} | ${outcome.language} |`;
  const tail = `${String(record?.latencyMs ?? "—")} | ${money(record)} |`;
  if (reading === undefined) {
    return `${head} falhou: ${outcome.failure?.kind ?? "?"} | | | | | | | | ${tail}`;
  }
  const cells = [
    choiceOf(reading, "act"),
    choiceOf(reading, "target"),
    choiceOf(reading, "tone"),
    choiceOf(reading, "topicType"),
    lieOf(reading),
    String(reading.confidence),
    reading.needsConfirmation ? "sim" : "não",
    reading.gaps.join(", ") || "—",
  ];
  return `${head} ${cells.join(" | ")} | ${tail}`;
}

function rawChoice(outcome: Outcome, id: string): string | undefined {
  const answer = outcome.reading?.answers[id];
  return answer?.type === "choice" ? answer.choice : undefined;
}

function hits(
  outcomes: readonly Outcome[],
  id: string,
  accepted: (line: SmokeLine) => readonly string[],
) {
  return outcomes.filter((outcome) => accepted(outcome.line).includes(rawChoice(outcome, id) ?? ""))
    .length;
}

function mean(values: readonly number[], digits: number): string {
  return values.length === 0
    ? "—"
    : (values.reduce((sum, value) => sum + value, 0) / values.length).toFixed(digits);
}

function languageSummary(outcomes: readonly Outcome[], language: Language): string {
  const mine = outcomes.filter((outcome) => outcome.language === language);
  const records = mine.flatMap((outcome) => (outcome.record === undefined ? [] : [outcome.record]));
  return [
    `| ${language}`,
    `${String(hits(mine, "act", (line) => line.acts))}/${String(mine.length)}`,
    `${String(hits(mine, "target", (line) => line.targets))}/${String(mine.length)}`,
    mean(
      mine.map((outcome) => outcome.reading?.confidence ?? 0),
      0,
    ),
    String(mine.filter((outcome) => outcome.reading?.needsConfirmation === false).length),
    mean(
      records.map((record) => record.latencyMs),
      0,
    ),
    `${mean(
      records.map((record) => record.inputTokens ?? 0),
      0,
    )} / ${mean(
      records.map((record) => record.outputTokens ?? 0),
      0,
    )}`,
    `${mean(
      records.map((record) => record.costUsd ?? 0),
      6,
    )} |`,
  ].join(" | ");
}

function agreement(outcomes: readonly Outcome[]): number {
  return LINES.filter((_, index) => {
    const pair = outcomes.filter((outcome) => outcome.index === index);
    const acts = pair.map((outcome) => rawChoice(outcome, "act"));
    return acts.length === 2 && acts[0] !== undefined && acts[0] === acts[1];
  }).length;
}

function report(outcomes: readonly Outcome[], config: ServerConfig): string {
  return [
    `## Smoke ao vivo do SOM (${config.systemOneModel})`,
    "",
    ...LINES.map((line, index) => `${String(index + 1)}. "${line.line}"`),
    "",
    "| # | língua | ato | alvo | tom | tópico | mentira | confiança (bp) | confirmar? | lacunas | ms | US$ |",
    "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |",
    ...outcomes.map(row),
    "",
    "| língua | ato certo | alvo certo | confiança média (bp) | seguem direto | ms médio | tokens (entrada / saída) | US$ médio por chamada |",
    "| --- | --- | --- | --- | --- | --- | --- | --- |",
    languageSummary(outcomes, "en"),
    languageSummary(outcomes, "pt"),
    "",
    `Mesmo ato em inglês e em português: ${String(agreement(outcomes))}/${String(LINES.length)}.`,
    "",
    distributionReport(
      outcomes.flatMap((outcome) => (outcome.record === undefined ? [] : [outcome.record])),
    ),
  ].join("\n");
}

function writeRecordings(setup: Setup, outcomes: readonly Outcome[]): void {
  const folder = join(setup.root, "packages", "ai", "test", "recordings");
  mkdirSync(folder, { recursive: true });
  for (const outcome of outcomes) {
    const name = `player-line-${String(outcome.index + 1)}-${outcome.language}.json`;
    const { request, response } = outcome.record ?? { request: null, response: null };
    const recording = { language: outcome.language, line: outcome.line.line, request, response };
    writeFileSync(join(folder, name), `${JSON.stringify(recording, null, 2)}\n`);
  }
}

function setupOrExit(): Setup {
  const paths = repositoryPaths();
  if (!paths.ok) {
    console.error(paths.error);
    process.exit(1);
  }
  loadEnvFileIfPresent(paths.value.envFile);
  const config = loadConfig(process.env, paths.value.root);
  const presets = loadPresets();
  if (!config.ok || config.value.aiApiKey === undefined || !presets.ok) {
    console.error(
      config.ok
        ? "Erro: OPENROUTER_API_KEY não está definida — Solução: defina a chave no ambiente ou no .env da raiz (o smoke:live nunca roda no CI)."
        : config.error,
    );
    process.exit(1);
  }
  return {
    config: config.value,
    apiKey: config.value.aiApiKey,
    presets: presets.value,
    root: paths.value.root,
  };
}

async function run(): Promise<void> {
  const { values } = parseArgs({
    options: {
      record: { type: "boolean", default: false },
      "text-only": { type: "boolean", default: false },
    },
  });
  const setup = setupOrExit();
  if (values["text-only"]) {
    console.log(await smokeText(setup.config, setup.presets));
    return;
  }
  const outcomes: Outcome[] = [];
  for (const [index, line] of LINES.entries()) {
    for (const language of ["en", "pt"] as const) {
      outcomes.push(await readOne(setup, line, index, language));
    }
  }
  console.log(report(outcomes, setup.config));
  if (values.record) {
    writeRecordings(setup, outcomes);
    console.log("\nGravações em packages/ai/test/recordings/ (rode npx prettier --write nelas).");
  }
  console.log(await smokeText(setup.config, setup.presets));
}

await run();
