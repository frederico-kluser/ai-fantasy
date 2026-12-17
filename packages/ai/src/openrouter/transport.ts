/**
 * The HTTP transport of the OpenRouter adapters (ai-integration §4.5): one JSON
 * POST under a deadline, up to 2 retries for 429 and 5xx, and the key redacted
 * from everything that comes back. Expected failures are values: nothing here
 * throws.
 *
 * - The deadline (`AI_TIMEOUT_MS`) covers the whole call, every attempt and
 *   every wait included; when it fires, the call is a `TIMEOUT`.
 * - A retry waits 500 ms, then 1000 ms, or longer when `Retry-After` (in
 *   seconds) asks for it. A connection that fails is not retried.
 * - A 2xx reply must be a JSON object free of `error`. An `error_type` of
 *   `refusal` or `content_policy_violation` ends the call as `REFUSED` at any
 *   HTTP status.
 */
import { setTimeout as delay } from "node:timers/promises";

import { z } from "zod";

import type { AiFailure } from "../ports.ts";
import type { JsonValue } from "../prompts/questions.ts";

/** A secret the transport reveals only to build the `Authorization` header. */
export interface ApiKey {
  reveal(): string;
}

/** The part of `fetch` the transport uses (tests pass a fake one). */
export type FetchLike = (url: string, init: RequestInit) => Promise<Response>;

/** How to reach the gateway; the I/O hooks default to the real ones. */
export interface TransportOptions {
  readonly apiKey: ApiKey;
  /** `AI_TIMEOUT_MS`: the deadline of the whole call, in milliseconds. */
  readonly timeoutMs: number;
  /** Transport retries for 429 and 5xx. The chat route manages its own attempts. */
  readonly retries?: number;
  /** Default: the global `fetch`. */
  readonly fetch?: FetchLike | undefined;
  /** Waits `ms`, or rejects when `signal` aborts. Default: `node:timers/promises`. */
  readonly sleep?: ((ms: number, signal: AbortSignal) => Promise<void>) | undefined;
  /** A signal that aborts after `ms`. Default: `AbortSignal.timeout`. */
  readonly deadline?: ((ms: number) => AbortSignal) | undefined;
  /** Milliseconds from any origin, for the latency. Default: `performance.now`. */
  readonly now?: (() => number) | undefined;
}

/** Most retries after the first request (ai-integration §4.5). */
export const MAX_RETRIES = 2;

/** The wait before the first retry; it doubles before each one after it. */
export const RETRY_BASE_MS = 500;

/** What replaces the key in anything that comes back from the gateway. */
export const REDACTED = "[redacted]";

/** Longest upstream message kept in a failure. */
const MAX_MESSAGE_LENGTH = 500;

/** `error_type` values that mean the model or the provider refused. */
const REFUSALS: ReadonlySet<string> = new Set(["refusal", "content_policy_violation"]);

/** How a call went: the last response, how many requests were sent and the time. */
export interface Exchange {
  /** HTTP status of the last response; `null` when none arrived. */
  readonly status: number | null;
  readonly attempts: number;
  readonly latencyMs: number;
  /** The last body (JSON, or its text when not JSON), redacted; `null` when none arrived. */
  readonly body: JsonValue | null;
  /** `null` when a 2xx JSON object without `error` came back. */
  readonly failure: AiFailure | null;
}

interface Io {
  readonly fetch: FetchLike;
  readonly sleep: (ms: number, signal: AbortSignal) => Promise<void>;
  readonly deadline: (ms: number) => AbortSignal;
  readonly now: () => number;
}

interface Context {
  readonly io: Io;
  readonly key: string;
  readonly signal: AbortSignal;
}

/** What one request gave. */
interface Attempt {
  readonly status: number | null;
  readonly body: JsonValue | null;
  readonly retryAfterMs: number;
  /** Set when no response came back: `TIMEOUT` or `NETWORK`. */
  readonly lost?: AiFailure;
}

function ioOf(options: TransportOptions): Io {
  return {
    fetch: options.fetch ?? ((url, init) => fetch(url, init)),
    sleep: options.sleep ?? ((ms, signal) => delay(ms, undefined, { signal })),
    deadline: options.deadline ?? ((ms) => AbortSignal.timeout(ms)),
    now: options.now ?? (() => performance.now()),
  };
}

function clip(message: string): string {
  return message.slice(0, MAX_MESSAGE_LENGTH);
}

/** `text` with every occurrence of `key` replaced by {@link REDACTED}. */
export function redact(text: string, key: string): string {
  return key.length === 0 ? text : text.replaceAll(key, REDACTED);
}

const jsonValue = z.json();

/** Redacts secrets in decoded JSON, including nested values and object keys. */
export function redactJson(value: JsonValue, key: string): JsonValue {
  if (typeof value === "string") {
    return redact(value, key);
  }
  if (Array.isArray(value)) {
    return value.map((item) => redactJson(item, key));
  }
  if (typeof value === "object" && value !== null) {
    return Object.fromEntries(
      Object.entries(value).map(([name, item]) => [redact(name, key), redactJson(item, key)]),
    );
  }
  return value;
}

/** Redaction after decoding covers JSON escape sequences in the key. */
function parseBody(text: string, key: string): JsonValue {
  try {
    const parsed: unknown = JSON.parse(text);
    return redactJson(jsonValue.parse(parsed), key);
  } catch {
    return redact(text, key);
  }
}

/** `Retry-After` in milliseconds; 0 when absent or not a number of seconds. */
function retryAfterMs(headers: Headers): number {
  const seconds = Number(headers.get("retry-after") ?? "");
  return Number.isFinite(seconds) && seconds > 0 ? Math.round(seconds * 1000) : 0;
}

function lostCall(error: unknown, context: Context): AiFailure {
  if (context.signal.aborted) {
    return { kind: "TIMEOUT" };
  }
  const message = error instanceof Error ? error.message : String(error);
  return { kind: "NETWORK", message: clip(redact(message, context.key)) };
}

async function attempt(url: string, init: RequestInit, context: Context): Promise<Attempt> {
  try {
    const response = await context.io.fetch(url, init);
    const text = await response.text();
    return {
      status: response.status,
      body: parseBody(text, context.key),
      retryAfterMs: retryAfterMs(response.headers),
    };
  } catch (error) {
    return { status: null, body: null, retryAfterMs: 0, lost: lostCall(error, context) };
  }
}

function isRetryable(status: number | null): boolean {
  return status !== null && (status === 429 || status >= 500);
}

function shouldRetry(last: Attempt): boolean {
  return isRetryable(last.status) && refusalOf(upstreamError(last.body)) === undefined;
}

/** The wait before retry number `retry` (1-based): growing, or what `Retry-After` asked. */
function waitBefore(retry: number, retryAfter: number): number {
  return Math.max(RETRY_BASE_MS * 2 ** (retry - 1), retryAfter);
}

/** Waits `ms`; `false` when the deadline fired first. */
async function pause(context: Context, ms: number): Promise<boolean> {
  try {
    await context.io.sleep(ms, context.signal);
    return true;
  } catch {
    return false;
  }
}

async function send(
  url: string,
  init: RequestInit,
  context: Context,
  retries: number,
): Promise<{ readonly last: Attempt; readonly attempts: number }> {
  let last = await attempt(url, init, context);
  let attempts = 1;
  while (shouldRetry(last) && attempts <= retries) {
    if (!(await pause(context, waitBefore(attempts, last.retryAfterMs)))) {
      return { last: { ...last, lost: { kind: "TIMEOUT" } }, attempts };
    }
    last = await attempt(url, init, context);
    attempts += 1;
  }
  return { last, attempts };
}

/** The `error` of a body: a string, or an object with `message` and `metadata.error_type`. */
const upstreamErrorSchema = z.object({
  error: z.union([
    z.string().transform((message) => ({ message, type: "" })),
    z
      .looseObject({
        message: z.string().catch(""),
        metadata: z.looseObject({ error_type: z.string().catch("") }).catch({ error_type: "" }),
      })
      .transform(({ message, metadata }) => ({ message, type: metadata.error_type })),
  ]),
});

type UpstreamError = z.output<typeof upstreamErrorSchema>["error"];

function upstreamError(body: JsonValue | null): UpstreamError | undefined {
  if (typeof body !== "object" || body === null || !Object.hasOwn(body, "error")) {
    return undefined;
  }
  const parsed = upstreamErrorSchema.safeParse(body);
  return parsed.success ? parsed.data.error : { message: "", type: "" };
}

function refusalOf(upstream: UpstreamError | undefined): AiFailure | undefined {
  return upstream !== undefined && REFUSALS.has(upstream.type)
    ? { kind: "REFUSED", message: clip(upstream.message) }
    : undefined;
}

function isJsonObject(body: JsonValue | null): boolean {
  return typeof body === "object" && body !== null && !Array.isArray(body);
}

/** A 2xx response is usable only as a JSON object without `error`. */
function successFailure(
  status: number,
  body: JsonValue | null,
  upstream: UpstreamError | undefined,
): AiFailure | null {
  if (upstream !== undefined) {
    const detail = upstream.message === "" ? "" : `: ${upstream.message}`;
    const message = clip(`HTTP ${String(status)} with an error${detail}`);
    return { kind: "INVALID_RESPONSE", message };
  }
  return isJsonObject(body) ? null : { kind: "INVALID_RESPONSE", message: "the body is not JSON" };
}

function failureOf(last: Attempt, attempts: number): AiFailure | null {
  if (last.lost !== undefined || last.status === null) {
    return last.lost ?? { kind: "NETWORK", message: "no response" };
  }
  const { status } = last;
  const upstream = upstreamError(last.body);
  const refusal = refusalOf(upstream);
  if (refusal !== undefined) {
    return refusal;
  }
  if (status >= 200 && status < 300) {
    return successFailure(status, last.body, upstream);
  }
  if (isRetryable(status)) {
    return { kind: "HTTP_RETRIES_EXHAUSTED", status, attempts };
  }
  return { kind: "HTTP_TERMINAL", status, message: upstream?.message ?? "" };
}

/**
 * POSTs `payload` as JSON to `url` with the key as a bearer token, retrying
 * 429 and 5xx, under the deadline of `options.timeoutMs`.
 *
 * @returns how the call went; `failure` is `null` when a 2xx JSON object
 *   without `error` came back.
 */
export async function postJson(
  url: string,
  payload: JsonValue,
  options: TransportOptions,
): Promise<Exchange> {
  const io = ioOf(options);
  const started = io.now();
  const signal = io.deadline(options.timeoutMs);
  const key = options.apiKey.reveal();
  const init: RequestInit = {
    method: "POST",
    headers: { authorization: `Bearer ${key}`, "content-type": "application/json" },
    body: JSON.stringify(payload),
    signal,
  };
  const { last, attempts } = await send(
    url,
    init,
    { io, key, signal },
    options.retries ?? MAX_RETRIES,
  );
  return {
    status: last.status,
    attempts,
    latencyMs: Math.round(io.now() - started),
    body: last.body,
    failure: failureOf(last, attempts),
  };
}
