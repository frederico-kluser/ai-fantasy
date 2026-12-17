/**
 * The distribution report of the live smoke test (build log §5, decision 9;
 * ai-integration §4.2). Decision 9 accepts a partial distribution (only some
 * of the options offered listed) when the listed probabilities sum to more
 * than 0 and at most 1.02 and, in a `choice`, the option chosen is the most
 * probable listed. The report measures, on the raw wire answers of the calls,
 * whether the SOM lists every option offered, what the listed probabilities
 * sum to and whether the choice is always the most probable.
 */
import type { ModelCallRecord } from "@ai-fantasy/ai";
import { z } from "zod";

/** The ceiling of the sum of a distribution (decision 9). */
const MAX_SUM = 1.02;

const questionsSchema = z.looseObject({
  questions: z.record(
    z.string(),
    z.looseObject({
      criteria: z.union([z.array(z.unknown()), z.record(z.string(), z.unknown())]).optional(),
    }),
  ),
});

const answersSchema = z.looseObject({ answers: z.record(z.string(), z.unknown()) });

const rankedSchema = z.looseObject({
  type: z.enum(["choice", "score"]),
  choice: z.string().optional(),
  probabilities: z.record(z.string(), z.number()).optional(),
});

/** One `choice` or `score` answer, measured. */
interface Spread {
  readonly type: "choice" | "score";
  /** How many options the question offered (levels, for a `score`). */
  readonly offered: number;
  /** How many options the distribution listed; 0 without a distribution. */
  readonly listed: number;
  /** How many listed options had a probability above 0. */
  readonly positive: number;
  readonly sum: number;
  /** In a `choice` with a distribution: whether the option chosen is the most probable listed. */
  readonly chosenIsTop: boolean;
}

function offeredBy(criteria: unknown): number {
  if (Array.isArray(criteria)) {
    return criteria.length;
  }
  return typeof criteria === "object" && criteria !== null ? Object.keys(criteria).length : 0;
}

function spreadOf(answer: unknown, criteria: unknown): Spread | undefined {
  const parsed = rankedSchema.safeParse(answer);
  if (!parsed.success) {
    return undefined;
  }
  const { type, choice, probabilities = {} } = parsed.data;
  const values = Object.values(probabilities);
  const chosen = choice === undefined ? undefined : probabilities[choice];
  return {
    type,
    offered: offeredBy(criteria),
    listed: values.length,
    positive: values.filter((probability) => probability > 0).length,
    sum: values.reduce((total, probability) => total + probability, 0),
    chosenIsTop: chosen !== undefined && chosen >= Math.max(...values),
  };
}

/** The measured answers of one call. */
function spreadsOf(record: ModelCallRecord): Spread[] {
  const request = questionsSchema.safeParse(record.request);
  const response = answersSchema.safeParse(record.response);
  if (!request.success || !response.success) {
    return [];
  }
  const { questions } = request.data;
  return Object.entries(response.data.answers).flatMap(([id, answer]) => {
    const spread = spreadOf(answer, questions[id]?.criteria);
    return spread === undefined ? [] : [spread];
  });
}

function range(values: readonly number[], digits: number): string {
  return values.length === 0
    ? "—"
    : `de ${Math.min(...values).toFixed(digits)} a ${Math.max(...values).toFixed(digits)}`;
}

function count(spreads: readonly Spread[], test: (spread: Spread) => boolean): string {
  return String(spreads.filter(test).length);
}

function summary(type: Spread["type"], all: readonly Spread[]): string[] {
  const answers = all.filter((spread) => spread.type === type);
  const listed = answers.filter((spread) => spread.listed > 0);
  const lines = [
    `- \`${type}\`: ${String(answers.length)} respostas; com distribuição: ${String(listed.length)}`,
    `  - listaram todas as opções oferecidas: ${count(listed, (s) => s.listed >= s.offered)}; parciais: ${count(listed, (s) => s.listed < s.offered)}`,
    `  - opções com probabilidade acima de 0 por resposta: ${range(
      listed.map((s) => s.positive),
      0,
    )}`,
    `  - soma listada: ${range(
      listed.map((s) => s.sum),
      4,
    )}; fora de (0; ${String(MAX_SUM)}]: ${count(listed, (s) => s.sum <= 0 || s.sum > MAX_SUM)}`,
  ];
  return type === "choice"
    ? [
        ...lines,
        `  - escolha que não é a mais provável listada: ${count(listed, (s) => !s.chosenIsTop)}`,
      ]
    : lines;
}

/** The decision 9 report, in Markdown, over the records of the calls. */
export function distributionReport(records: readonly ModelCallRecord[]): string {
  const spreads = records.flatMap(spreadsOf);
  return [
    "### Distribuições do SOM (decisão 9 do diário)",
    "",
    ...summary("choice", spreads),
    ...summary("score", spreads),
  ].join("\n");
}
