/**
 * Public API of `@ai-fantasy/ai/openrouter`, the OpenRouter adapters. Only
 * `apps/server` may import it (overview §2). The decisions adapter of the SOM
 * arrived with AI-02 and the chat adapter of the text model with AI-03.
 */
export {
  createDecisionsClient,
  decisionsBody,
  DECISIONS_URL,
  neutralAnswers,
  type DecisionsClientOptions,
} from "./decisions.ts";
export { chatBody, CHAT_URL, createChatClient, type ChatClientOptions } from "./chat.ts";
export {
  MAX_RETRIES,
  postJson,
  REDACTED,
  redact,
  RETRY_BASE_MS,
  type ApiKey,
  type Exchange,
  type FetchLike,
  type TransportOptions,
} from "./transport.ts";
