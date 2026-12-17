/** Opt-in loopback bridge for offline test design and manual remote evaluation. */
import { createHash, timingSafeEqual } from "node:crypto";

import rateLimit from "@fastify/rate-limit";
import type { JsonValue } from "@ai-fantasy/ai";
import {
  decisionsBody,
  DECISIONS_URL,
  postJson,
  type TransportOptions,
} from "@ai-fantasy/ai/openrouter";
import Fastify from "fastify";

import { evaluationBudget, type EvaluationLimits } from "./social-evaluation-budget.ts";
import {
  evaluationRequest,
  observedReceipt,
  parseEvaluationReply,
  type EvaluationRequest,
} from "./social-evaluation-schema.ts";

export interface SocialEvaluationOptions {
  readonly transport: TransportOptions;
  readonly accessToken: string;
  readonly limits: EvaluationLimits;
  readonly publicCatalog?: JsonValue;
  readonly onAttempt?: (attempt: EvaluationAttempt) => void;
}

/** Redacted accounting record for an actual upstream request. */
export interface EvaluationAttempt {
  readonly requestHash: string;
  readonly model: string;
  readonly resolved: string | null;
  readonly provider: string | null;
  readonly status: number | null;
  readonly latencyMs: number;
  readonly costUsd: number | null;
  readonly inputTokens: number | null;
  readonly outputTokens: number | null;
  readonly reason: string | null;
}

/** A dedicated route. It is not registered by the site's server. */
export const SOCIAL_EVAL_PATH = "/api/evaluation/decisions";
const MAX_BODY_BYTES = 16_384;

function isAuthorized(header: string | undefined, token: string): boolean {
  const supplied = Buffer.from(header ?? "");
  const expected = Buffer.from(`Bearer ${token}`);
  return supplied.length === expected.length && timingSafeEqual(supplied, expected);
}

const fixedFetch: NonNullable<TransportOptions["fetch"]> = (url, init) =>
  fetch(url, { ...init, redirect: "error" });

function receiptFields(payload: unknown) {
  const { model: resolved = null, provider = null, usage } = observedReceipt(payload) ?? {};
  const {
    cost: costUsd = null,
    input_tokens: inputTokens = null,
    output_tokens: outputTokens = null,
  } = usage ?? {};
  return { resolved, provider, costUsd, inputTokens, outputTokens };
}

async function callEvaluation(body: EvaluationRequest, transport: TransportOptions) {
  const { model, questions, state, session_id: sessionId } = body;
  const payload = decisionsBody({ questions, state, sessionId }, model);
  const exchange = await postJson(DECISIONS_URL, payload, transport);
  const result = exchange.failure === null ? parseEvaluationReply(exchange.body, questions) : null;
  const attempt: EvaluationAttempt = {
    requestHash: createHash("sha256").update(JSON.stringify(payload)).digest("hex"),
    model,
    ...receiptFields(exchange.body),
    status: exchange.status,
    latencyMs: exchange.latencyMs,
    reason: result === null ? (exchange.failure?.kind ?? "INVALID_RESPONSE") : null,
  };
  return { result, attempt };
}

function requireAccessToken(token: string) {
  if (token.length < 24) {
    throw new RangeError("evaluation token must have at least 24 characters");
  }
}

function errorBody(message: string) {
  return { error: { message } };
}

/** Creates an isolated server with fixed upstream, no browser routes and an in-memory ledger. */
export async function buildSocialEvaluation(options: SocialEvaluationOptions) {
  requireAccessToken(options.accessToken);
  const app = Fastify({ logger: false, bodyLimit: MAX_BODY_BYTES });
  await app.register(rateLimit, { global: true, max: 60, timeWindow: 60_000 });
  const catalog = options.publicCatalog;
  if (catalog !== undefined) app.get("/models", () => catalog);
  const budget = evaluationBudget(options.limits);
  const transport = {
    ...options.transport,
    fetch: options.transport.fetch ?? fixedFetch,
    retries: 0,
  };
  app.post(SOCIAL_EVAL_PATH, async (req, reply) => {
    if (
      !isAuthorized(req.headers.authorization, options.accessToken) ||
      req.headers.origin !== undefined
    ) {
      return reply.code(403).send(errorBody("Evaluation access denied."));
    }
    const body = evaluationRequest.safeParse(req.body);
    if (!body.success) {
      return reply.code(400).send(errorBody("Invalid decision evaluation request."));
    }
    if (!budget.reserve()) {
      return reply.code(402).send(errorBody("Evaluation budget or call limit reached."));
    }
    const { result, attempt } = await callEvaluation(body.data, transport);
    budget.settle(attempt.costUsd ?? undefined, result === null);
    options.onAttempt?.(attempt);
    if (result === null) {
      return reply.code(502).send(errorBody("Decision result unavailable."));
    }
    return reply.send(result);
  });
  return { app, ledger: () => budget.snapshot() };
}

/** Starts the bridge on a random loopback port in the evaluation executor. */
export async function startSocialEvaluation(options: SocialEvaluationOptions) {
  const { app, ledger } = await buildSocialEvaluation(options);
  const url = await app.listen({ host: "127.0.0.1", port: 0 });
  return { url: new URL(SOCIAL_EVAL_PATH, url).href, stop: () => app.close(), ledger };
}
