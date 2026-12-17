/** The OpenRouter adapter of the text model (ai-integration §5.2). */
import { err, ok, type Result } from "@ai-fantasy/engine";
import { z } from "zod";

import { MAX_FALA_LENGTH, MAX_GESTO_LENGTH } from "../line.ts";
import type { AiFailure, RenderReply, RenderRequest, TextModelPort } from "../ports.ts";
import type { JsonValue } from "../prompts/questions.ts";
import { TEXT_PROMPT_VERSION } from "../prompts/text.ts";
import type { ModelCallRecord } from "../record.ts";
import { postJson, redactJson, type Exchange, type TransportOptions } from "./transport.ts";

/** OpenRouter's non-streaming chat completions route. */
export const CHAT_URL = "https://openrouter.ai/api/v1/chat/completions";

/** Configuration and test I/O of the chat adapter. */
export interface ChatClientOptions extends TransportOptions {
  readonly model: string;
  readonly temperature: number;
  readonly reasoningEffort?: "low" | "medium" | "high" | undefined;
  readonly onRecord?: ((record: ModelCallRecord) => void) | undefined;
}

/** This budget includes reasoning tokens as well as the short JSON output. */
const MAX_COMPLETION_TOKENS = 1536;

const FORMAT: JsonValue = {
  type: "json_schema",
  json_schema: {
    name: "encenacao",
    strict: true,
    schema: {
      type: "object",
      properties: {
        fala: { type: "string", maxLength: MAX_FALA_LENGTH, description: "A fala do personagem." },
        gesto: { type: "string", maxLength: MAX_GESTO_LENGTH, description: "Um gesto observável." },
      },
      required: ["fala", "gesto"],
      additionalProperties: false,
    },
  },
};

/** The gateway request has no headers and only sends the symbolic package as the user message. */
export function chatBody(
  request: RenderRequest,
  config: Pick<ChatClientOptions, "model" | "temperature" | "reasoningEffort">,
): JsonValue {
  const reasoning =
    config.reasoningEffort === undefined
      ? { enabled: false, exclude: true }
      : { effort: config.reasoningEffort, exclude: true };
  return {
    model: config.model,
    messages: [
      { role: "system", content: request.system },
      { role: "user", content: JSON.stringify(request.package) },
    ],
    stream: false,
    temperature: config.temperature,
    max_tokens: MAX_COMPLETION_TOKENS,
    reasoning,
    provider: { require_parameters: true },
    response_format: FORMAT,
  };
}

const jsonValue = z.json();
const choiceEnvelope = z.object({
  choices: z.array(
    z.object({
      finish_reason: z.string().nullable().optional(),
      error: z.unknown().optional(),
      message: z
        .object({
          content: z.string().nullable().optional(),
          refusal: z.string().nullable().optional(),
        })
        .optional(),
    }),
  ),
});
const usageEnvelope = z.object({
  model: z.string().min(1).optional().catch(undefined),
  usage: z
    .object({
      prompt_tokens: z.int().nonnegative().optional().catch(undefined),
      completion_tokens: z.int().nonnegative().optional().catch(undefined),
      cost: z.number().nonnegative().optional().catch(undefined),
    })
    .optional()
    .catch(undefined),
});

function decoded(text: string): JsonValue | undefined {
  try {
    const raw: unknown = JSON.parse(text);
    return jsonValue.safeParse(raw).data;
  } catch {
    return undefined;
  }
}

function isObject(value: JsonValue | undefined): value is Readonly<Record<string, JsonValue>> {
  return (
    value !== undefined && value !== null && typeof value === "object" && !Array.isArray(value)
  );
}

/** The model's content is another serialized JSON value inside the wire JSON. */
function cleanChoice(choice: JsonValue, key: string): JsonValue {
  if (!isObject(choice) || !isObject(choice["message"])) {
    return choice;
  }
  const message = choice["message"];
  const { content } = message;
  const value = typeof content === "string" ? decoded(content) : undefined;
  if (value === undefined) {
    return choice;
  }
  const cleaned = JSON.stringify(redactJson(value, key));
  return cleaned === JSON.stringify(value)
    ? choice
    : { ...choice, message: { ...message, content: cleaned } };
}

function cleanBody(body: JsonValue | null, key: string): JsonValue | null {
  return isObject(body) && Array.isArray(body["choices"])
    ? { ...body, choices: body["choices"].map((choice: JsonValue) => cleanChoice(choice, key)) }
    : body;
}

function invalid(message: string): Result<never, AiFailure> {
  return err({ kind: "INVALID_RESPONSE", message });
}

function decodedLine(content: string | null | undefined): Result<JsonValue, AiFailure> {
  const line = typeof content === "string" ? decoded(content) : undefined;
  return line === undefined ? invalid("the chat content was not JSON") : ok(line);
}

function choiceRefusal(
  choice: z.output<typeof choiceEnvelope>["choices"][number],
): AiFailure | undefined {
  const refusal = choice.message?.refusal ?? "";
  return choice.finish_reason === "content_filter" || refusal !== ""
    ? { kind: "REFUSED", message: refusal || "content_filter" }
    : undefined;
}

function lineFrom(body: JsonValue | null): Result<JsonValue, AiFailure> {
  const choice = choiceEnvelope.safeParse(body).data?.choices[0];
  if (choice === undefined) {
    return invalid("no usable chat choice");
  }
  const { finish_reason: finish, error, message } = choice;
  const refusal = choiceRefusal(choice);
  if (refusal !== undefined) {
    return err(refusal);
  }
  if (finish !== "stop" || (error !== null && error !== undefined)) {
    return invalid(
      finish === "length"
        ? "the chat reply reached the token limit"
        : "the chat reply was incomplete",
    );
  }
  return decodedLine(message?.content);
}

type Charge = Pick<ModelCallRecord, "modelResolved" | "inputTokens" | "outputTokens" | "costUsd">;

function chargeFrom(body: JsonValue | null): Charge {
  const parsed = usageEnvelope.safeParse(body).data;
  const { prompt_tokens, completion_tokens, cost } = parsed?.usage ?? {};
  return {
    modelResolved: parsed?.model ?? null,
    inputTokens: prompt_tokens ?? null,
    outputTokens: completion_tokens ?? null,
    costUsd: cost ?? null,
  };
}

function withUsage(
  line: JsonValue,
  charge: Charge,
  latencyMs: number,
): Result<RenderReply, AiFailure> {
  const { modelResolved, inputTokens, outputTokens, costUsd } = charge;
  if (modelResolved === null || inputTokens === null || outputTokens === null || costUsd === null) {
    return invalid("the chat response did not report the model and usage");
  }
  return ok({
    line,
    usage: { model: modelResolved, inputTokens, outputTokens, costUsd, latencyMs },
  });
}

interface RecordedChat {
  readonly model: string;
  readonly request: JsonValue;
  readonly exchange: Exchange;
  readonly charge: Charge;
  readonly failure: AiFailure | null;
}

function asRecord(call: RecordedChat): ModelCallRecord {
  const { model, request, exchange, charge, failure } = call;
  return {
    role: "textModel",
    model,
    promptVersion: TEXT_PROMPT_VERSION,
    request,
    response: exchange.body,
    status: exchange.status,
    attempts: exchange.attempts,
    latencyMs: exchange.latencyMs,
    ...charge,
    failure,
  };
}

/** One model call per invocation. The staging service decides whether another attempt is warranted. */
export function createChatClient(options: ChatClientOptions): TextModelPort {
  return {
    async renderLine(input) {
      const key = options.apiKey.reveal();
      const request = redactJson(chatBody(input, options), key);
      const raw = await postJson(CHAT_URL, request, { ...options, retries: 0 });
      const exchange = { ...raw, body: cleanBody(raw.body, key) };
      const charge = chargeFrom(exchange.body);
      const line = exchange.failure === null ? lineFrom(exchange.body) : err(exchange.failure);
      const result = line.ok ? withUsage(line.value, charge, exchange.latencyMs) : line;
      const failure = result.ok ? null : result.error;
      options.onRecord?.(asRecord({ model: options.model, request, exchange, charge, failure }));
      return result;
    },
  };
}
