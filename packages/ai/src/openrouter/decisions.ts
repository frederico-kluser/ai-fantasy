/**
 * The SOM adapter (ai-integration §3 and §4): it sends a {@link DecisionCall} to
 * the OpenRouter decisions route and gives the answers back in the neutral form
 * of the {@link SystemOnePort}. Only the server imports it (overview §2).
 *
 * - The body is `{ model, state, questions, session_id? }`, never with sampling
 *   parameters such as `temperature` or `max_tokens`. The transport assigns a
 *   wire alias to any question id outside the gateway contract and restores
 *   each accepted answer to its original id.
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
import type { AiFailure, CallUsage, DecisionReply, SystemOnePort } from "../ports.ts";
import type { DecisionCall, JsonValue, Question } from "../prompts/questions.ts";
import { PROMPT_VERSION } from "../prompts/version.ts";
import type { ModelCallRecord } from "../record.ts";
import { postJson, type Exchange, type TransportOptions } from "./transport.ts";

/** The v1 decisions route of the OpenRouter gateway (ai-integration §3). */
export const DECISIONS_URL = "https://openrouter.ai/api/v1/decisions";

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

const QUESTION_KEY_LIMIT = 64;
const WIRE_QUESTION_ID = /^[A-Za-z0-9_-]{1,64}$/u;

function availableAlias(id: string, used: ReadonlySet<string>): string {
  const stem = id.replace(/[^A-Za-z0-9_-]/gu, "_") || "_";
  let alias = stem.slice(0, QUESTION_KEY_LIMIT);
  for (let number = 2; used.has(alias); number += 1) {
    const suffix = `_${String(number)}`;
    alias = `${stem.slice(0, QUESTION_KEY_LIMIT - suffix.length)}${suffix}`;
  }
  return alias;
}

function wireCall(call: DecisionCall, model: string) {
  const used = new Set(Object.keys(call.questions).filter((id) => WIRE_QUESTION_ID.test(id)));
  const originalIds = new Map<string, string>();
  const questions = Object.fromEntries(
    Object.entries(call.questions).map(([id, question]) => {
      const alias = WIRE_QUESTION_ID.test(id) ? id : availableAlias(id, used);
      used.add(alias);
      originalIds.set(alias, id);
      return [alias, questionJson(question)];
    }),
  );
  const body = { model, state: call.state, questions };
  return {
    body: call.sessionId === undefined ? body : { ...body, session_id: call.sessionId },
    originalIds,
  };
}

/** The wire body of a call: `{ model, state, questions, session_id? }`. */
export function decisionsBody(call: DecisionCall, model: string): JsonValue {
  return wireCall(call, model).body;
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

function restoreAnswers(
  answers: Readonly<Record<string, unknown>>,
  originalIds: ReadonlyMap<string, string>,
): Result<Record<string, unknown>, AiFailure> {
  const restored: [string, unknown][] = [];
  for (const [alias, answer] of Object.entries(answers)) {
    const original = originalIds.get(alias);
    if (original === undefined) {
      return err({ kind: "INVALID_RESPONSE", message: "the reply contains an unasked question" });
    }
    restored.push([original, answer]);
  }
  return ok(Object.fromEntries(restored));
}

interface DecisionExchange {
  readonly reply: Result<DecisionReply, AiFailure>;
  readonly usage: CallUsage | null;
}

function readReply(exchange: Exchange, originalIds: ReadonlyMap<string, string>): DecisionExchange {
  if (exchange.failure !== null) {
    return { reply: err(exchange.failure), usage: null };
  }
  const reply = replySchema.safeParse(exchange.body);
  if (!reply.success) {
    const message = `the reply is off the decisions contract: ${issuePaths(reply.error)}`;
    return { reply: err({ kind: "INVALID_RESPONSE", message }), usage: null };
  }
  const { model, answers, usage: wireUsage } = reply.data;
  const usage = {
    model,
    inputTokens: wireUsage.input_tokens,
    outputTokens: wireUsage.output_tokens,
    costUsd: wireUsage.cost,
    latencyMs: exchange.latencyMs,
  };
  const restored = restoreAnswers(answers, originalIds);
  return {
    reply: restored.ok ? ok({ answers: neutralAnswers(restored.value), usage }) : restored,
    usage,
  };
}

function recordOf(
  model: string,
  request: JsonValue,
  exchange: Exchange,
  { reply, usage }: DecisionExchange,
): ModelCallRecord {
  return {
    role: "systemOne",
    model,
    modelResolved: usage?.model ?? null,
    promptVersion: PROMPT_VERSION,
    request,
    response: exchange.body,
    status: exchange.status,
    attempts: exchange.attempts,
    latencyMs: exchange.latencyMs,
    costUsd: usage?.costUsd ?? null,
    inputTokens: usage?.inputTokens ?? null,
    outputTokens: usage?.outputTokens ?? null,
    failure: reply.ok ? null : reply.error,
  };
}

/**
 * A {@link SystemOnePort} over the OpenRouter decisions route.
 *
 * @example
 * const systemOne = createDecisionsClient({ apiKey, model, timeoutMs: 15000 });
 * const reading = await readPlayerLine(systemOne, input, presets);
 */
export function createDecisionsClient(options: DecisionsClientOptions): SystemOnePort {
  return {
    async decide(call) {
      const { body, originalIds } = wireCall(call, options.model);
      const exchange = await postJson(DECISIONS_URL, body, options);
      const response = readReply(exchange, originalIds);
      options.onRecord?.(recordOf(options.model, body, exchange, response));
      return response.reply;
    },
  };
}
