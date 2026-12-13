/**
 * The SOM adapter (ai-integration §3 and §4): it sends a {@link DecisionCall} to
 * the OpenRouter decisions route and gives the answers back in the neutral form
 * of the {@link SystemOnePort}. Only the server imports it (overview §2).
 *
 * - The body is `{ model, state, questions, session_id? }`, never with sampling
 *   parameters such as `temperature` or `max_tokens`.
 * - The route answers a `score` with the index of the level (0..8); the
 *   neutral form is the 2..10 ruler, so the adapter adds 2 to `score` and to
 *   the keys of its `probabilities`, and drops `legend` (an echo of the levels
 *   sent). Everything else in the answers passes untouched: the closed
 *   validation (`validateAnswers`) refuses what it does not know.
 * - The envelope of the reply (`model`, `answers`, `usage`) is checked with
 *   Zod; a reply off the contract is `INVALID_RESPONSE`.
 * - Every call, failed or not, leaves a {@link ModelCallRecord} through
 *   `onRecord`.
 */
import { err, ok, type Result } from "@ai-fantasy/engine";
import { z } from "zod";

import { SCORE_MIN } from "../convert.ts";
import type { AiFailure, DecisionReply, SystemOnePort } from "../ports.ts";
import type { DecisionCall, JsonValue, Question } from "../prompts/questions.ts";
import { PROMPT_VERSION } from "../prompts/version.ts";
import type { ModelCallRecord } from "../record.ts";
import { postJson, type Exchange, type TransportOptions } from "./transport.ts";

/** The decisions route of the OpenRouter gateway (alpha; ai-integration §3). */
export const DECISIONS_URL = "https://openrouter.ai/api/alpha/decisions";

/** How to build a decisions client. */
export interface DecisionsClientOptions extends TransportOptions {
  /** `AI_SOM_MODEL`: the model id asked for. */
  readonly model: string;
  /** Receives the record of every call (ai-integration §6). */
  readonly onRecord?: ((record: ModelCallRecord) => void) | undefined;
}

/** A question as JSON: a `noul` without rubrics has no `criteria` key at all. */
function questionJson(question: Question): JsonValue {
  if (question.type !== "noul") {
    return question;
  }
  const { criteria, ...rest } = question;
  return criteria === undefined ? rest : { ...rest, criteria };
}

/** The wire body of a call: `{ model, state, questions, session_id? }`. */
export function decisionsBody(call: DecisionCall, model: string): JsonValue {
  const questions = Object.fromEntries(
    Object.entries(call.questions).map(([id, question]) => [id, questionJson(question)]),
  );
  const body = { model, state: call.state, questions };
  return call.sessionId === undefined ? body : { ...body, session_id: call.sessionId };
}

const replySchema = z.object({
  model: z.string().min(1),
  answers: z.record(z.string(), z.unknown()),
  usage: z.object({
    input_tokens: z.int().min(0),
    output_tokens: z.int().min(0),
    cost: z.number().min(0),
  }),
});

/** A key of a level index in the wire `probabilities` of a `score`. */
const LEVEL_INDEX = /^\d+$/u;

function shiftLevel(level: string): string {
  return LEVEL_INDEX.test(level) ? String(Number(level) + SCORE_MIN) : level;
}

const levelsSchema = z.record(z.string(), z.unknown());

function shiftLevels(probabilities: unknown): unknown {
  const levels = levelsSchema.safeParse(probabilities);
  if (!levels.success) {
    return probabilities;
  }
  return Object.fromEntries(
    Object.entries(levels.data).map(([level, probability]) => [shiftLevel(level), probability]),
  );
}

function neutralField(field: string, value: unknown): unknown {
  if (field === "score" && typeof value === "number") {
    return value + SCORE_MIN;
  }
  return field === "probabilities" ? shiftLevels(value) : value;
}

const wireScoreSchema = z.looseObject({ type: z.literal("score") });

/** One wire answer in the neutral form: only a `score` changes. */
function neutralAnswer(answer: unknown): unknown {
  const score = wireScoreSchema.safeParse(answer);
  if (!score.success) {
    return answer;
  }
  const fields = Object.entries(score.data).filter(([field]) => field !== "legend");
  return Object.fromEntries(fields.map(([field, value]) => [field, neutralField(field, value)]));
}

/**
 * The answers of the decisions route in the neutral form of the port: each
 * `score` on the 2..10 ruler (index + 2, also in the keys of its
 * `probabilities`) and without its `legend`; any other answer as it came.
 */
export function neutralAnswers(
  answers: Readonly<Record<string, unknown>>,
): Record<string, unknown> {
  return Object.fromEntries(
    Object.entries(answers).map(([id, answer]) => [id, neutralAnswer(answer)]),
  );
}

function issuePaths(error: z.ZodError): string {
  return error.issues.map((issue) => issue.path.join(".") || "(body)").join(" | ");
}

function readReply(exchange: Exchange): Result<DecisionReply, AiFailure> {
  const reply = replySchema.safeParse(exchange.body);
  if (!reply.success) {
    const message = `the reply is off the decisions contract: ${issuePaths(reply.error)}`;
    return err({ kind: "INVALID_RESPONSE", message });
  }
  const { model, answers, usage } = reply.data;
  return ok({
    answers: neutralAnswers(answers),
    usage: {
      model,
      inputTokens: usage.input_tokens,
      outputTokens: usage.output_tokens,
      costUsd: usage.cost,
      latencyMs: exchange.latencyMs,
    },
  });
}

type RecordUsage = Pick<
  ModelCallRecord,
  "modelResolved" | "costUsd" | "inputTokens" | "outputTokens" | "failure"
>;

const NO_USAGE = { modelResolved: null, costUsd: null, inputTokens: null, outputTokens: null };

function recordUsage(reply: Result<DecisionReply, AiFailure>): RecordUsage {
  if (!reply.ok) {
    return { ...NO_USAGE, failure: reply.error };
  }
  const { model, costUsd, inputTokens, outputTokens } = reply.value.usage;
  return { modelResolved: model, costUsd, inputTokens, outputTokens, failure: null };
}

function recordOf(
  model: string,
  request: JsonValue,
  exchange: Exchange,
  reply: Result<DecisionReply, AiFailure>,
): ModelCallRecord {
  const { modelResolved, costUsd, inputTokens, outputTokens, failure } = recordUsage(reply);
  return {
    role: "systemOne",
    model,
    modelResolved,
    promptVersion: PROMPT_VERSION,
    request,
    response: exchange.body,
    status: exchange.status,
    attempts: exchange.attempts,
    latencyMs: exchange.latencyMs,
    costUsd,
    inputTokens,
    outputTokens,
    failure,
  };
}

/**
 * A {@link SystemOnePort} over the OpenRouter decisions route.
 *
 * @example
 * const systemOne = createDecisionsClient({ apiKey, model: "typesafe/jev-1.14", timeoutMs: 15000 });
 * const reading = await readPlayerLine(systemOne, input, presets);
 */
export function createDecisionsClient(options: DecisionsClientOptions): SystemOnePort {
  return {
    async decide(call) {
      const request = decisionsBody(call, options.model);
      const exchange = await postJson(DECISIONS_URL, request, options);
      const reply = exchange.failure === null ? readReply(exchange) : err(exchange.failure);
      options.onRecord?.(recordOf(options.model, request, exchange, reply));
      return reply;
    },
  };
}
