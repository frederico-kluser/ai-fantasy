/**
 * What one model call leaves in the session record (ai-integration §6): the
 * role, the model asked for and the one the gateway resolved, the request as
 * sent, the raw response, how the call ended, the time and the cost. The key
 * never appears: it only travels in a request header, and the adapters redact
 * it from everything the gateway sends back. The replay reads these records and
 * never calls a model.
 */
import type { AiFailure } from "./ports.ts";
import type { JsonValue } from "./prompts/questions.ts";
import type { AiRole } from "./roles.ts";

/** The record of one model call, as JSON for the session record. */
export interface ModelCallRecord {
  /** Which role was called. */
  readonly role: AiRole;
  /** The model id asked for (configuration data, never an identifier). */
  readonly model: string;
  /** The model id the gateway resolved; `null` when no usable reply came back. */
  readonly modelResolved: string | null;
  /** The version of the prompts and question sets of the call (`PROMPT_VERSION`). */
  readonly promptVersion: string;
  /** The request body as sent. */
  readonly request: JsonValue;
  /**
   * The body of the last response: its JSON, or its text when it is not JSON;
   * `null` when no response arrived (time out, network).
   */
  readonly response: JsonValue | null;
  /** The HTTP status of the last response; `null` when none arrived. */
  readonly status: number | null;
  /** How many requests were sent: 1, plus the retries. */
  readonly attempts: number;
  /** Wall time of the whole call, retries and waits included, in milliseconds. */
  readonly latencyMs: number;
  /** What the gateway charged, in US dollars; `null` when no usable reply came back. */
  readonly costUsd: number | null;
  readonly inputTokens: number | null;
  readonly outputTokens: number | null;
  /**
   * Why the call failed; `null` when the reply was usable. The answers of a
   * usable reply are still validated afterwards (ai-integration §4.2).
   */
  readonly failure: AiFailure | null;
}
