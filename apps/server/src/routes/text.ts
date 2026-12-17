/** Local staging of already resolved acts (overview §5, ai-integration §5). */
import {
  possibleInventedFact,
  readyText,
  renderText,
  textBudgetReached,
  textRenderRequestSchema,
  TEXT_PROMPT_VERSION,
  validateLine,
  type RenderedLine,
  type TextModelSource,
  type TextRenderRequest,
  type TextRenderResult,
} from "@ai-fantasy/ai";
import { canonicalize } from "@ai-fantasy/engine";
import type { FastifyPluginCallback } from "fastify";

import { API_ERRORS, sendError } from "../errors.ts";
import { createKeyedQueue } from "../keyed-queue.ts";

interface TextRoutesOptions {
  readonly textModel: TextModelSource;
  readonly cacheModel: string;
  readonly ceilingUsd: number | undefined;
}

interface Conversation {
  spentUsd: number;
  readonly cache: Map<string, RenderedLine>;
}

function cacheHit(request: TextRenderRequest, line: RenderedLine): TextRenderResult {
  return {
    fact: request.fact,
    line,
    outcome: "MODEL",
    reason: null,
    cached: true,
    budgetExceeded: false,
    possibleInventedFact: possibleInventedFact(line, request.package),
    attempts: [],
    validation: [],
    costUsd: 0,
  };
}

async function stage(
  request: TextRenderRequest,
  conversation: Conversation,
  options: TextRoutesOptions,
): Promise<TextRenderResult> {
  conversation.spentUsd = Math.max(request.spentUsd, conversation.spentUsd);
  const budget = { spentUsd: conversation.spentUsd, ceilingUsd: options.ceilingUsd };
  if (textBudgetReached(budget)) {
    return readyText(request, "BUDGET_EXCEEDED", true);
  }
  const key = canonicalize([request.package, options.cacheModel, TEXT_PROMPT_VERSION]);
  const cached = conversation.cache.get(key);
  if (cached !== undefined && validateLine(cached, request.knownNames).ok) {
    return cacheHit(request, cached);
  }
  const result = await renderText(request, options.textModel, budget);
  conversation.spentUsd += result.costUsd;
  if (result.outcome === "MODEL") {
    conversation.cache.set(key, result.line);
  }
  return result;
}

/** The staging endpoint, with ordered calls and cache entries scoped to each conversation. */
export const textRoutes: FastifyPluginCallback<TextRoutesOptions> = (app, options, done) => {
  const conversations = new Map<string, Conversation>();
  const enqueue = createKeyedQueue();
  app.removeContentTypeParser("text/plain");
  app.post("/api/text/render", async (request, reply) => {
    const parsed = textRenderRequestSchema.safeParse(request.body);
    if (!parsed.success) {
      return sendError(reply, 400, API_ERRORS.invalidTextRender);
    }
    const { conversationId } = parsed.data;
    const conversation = conversations.get(conversationId) ?? { spentUsd: 0, cache: new Map() };
    conversations.set(conversationId, conversation);
    const result = await enqueue(conversationId, () => stage(parsed.data, conversation, options));
    request.log.info(
      { outcome: result.outcome, reason: result.reason, cached: result.cached },
      "act staged",
    );
    return result;
  });
  done();
};
