/**
 * Test doubles for the OpenRouter adapters: a scripted `fetch` that never
 * touches the network, and JSON responses. Not production code: it lives
 * outside `src/`, so it is out of coverage and mutation.
 */
import type { FetchLike } from "../src/openrouter/transport.ts";

/** A recognizable fake key: tests check it never leaks. */
export const FAKE_KEY = "sk-or-v1-TEST-ONLY-ai-0000-never-a-real-key";

/** The fake key wrapped the way the server passes it. */
export const FAKE_API_KEY = { reveal: () => FAKE_KEY };

/** One request the scripted fetch received. */
export interface FetchCall {
  readonly url: string;
  readonly init: RequestInit;
}

/** A fetch that answers with the scripted responses in turn and keeps the requests. */
export interface ScriptedFetch {
  readonly fetch: FetchLike;
  readonly calls: FetchCall[];
}

/**
 * A fetch that answers the n-th request with the n-th response; a request
 * beyond the script is a network failure.
 */
export function scriptedFetch(...responses: readonly Response[]): ScriptedFetch {
  const calls: FetchCall[] = [];
  const fetch: FetchLike = (url, init) => {
    calls.push({ url, init });
    const response = responses[calls.length - 1];
    return response === undefined
      ? Promise.reject(new TypeError("fetch failed: no scripted response"))
      : Promise.resolve(response);
  };
  return { fetch, calls };
}

/** A JSON response with `status`, `body` and extra headers. */
export function json(
  status: number,
  body: unknown,
  headers: Record<string, string> = {},
): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json", ...headers },
  });
}

/** The request body the n-th call sent, as text (the transport always sends a string). */
export function sentText(fetch: ScriptedFetch, index = 0): string {
  const body = fetch.calls[index]?.init.body;
  return typeof body === "string" ? body : "";
}

/** The request body the n-th call sent, parsed. */
export function sentBody(fetch: ScriptedFetch, index = 0): unknown {
  return JSON.parse(sentText(fetch, index));
}

/** The headers the n-th call sent. */
export function sentHeaders(fetch: ScriptedFetch, index = 0): Headers {
  return new Headers(fetch.calls[index]?.init.headers);
}

/** Transport options with no clock and no waits: the deadline never fires. */
export const INSTANT = {
  sleep: () => Promise.resolve(),
  deadline: () => new AbortController().signal,
  now: () => 0,
} as const;

/** A clock that reads `times` in turn and then stays on the last one. */
export function clock(...times: readonly number[]): () => number {
  let read = 0;
  return () => {
    read += 1;
    return times[Math.min(read, times.length) - 1] ?? 0;
  };
}

/** A deadline that has already fired: `fetch` sees an aborted signal. */
export function firedDeadline(): AbortSignal {
  const controller = new AbortController();
  controller.abort(new DOMException("The operation timed out.", "TimeoutError"));
  return controller.signal;
}

/** A fetch whose signal fired: it rejects the way `fetch` does on abort. */
export const abortingFetch: FetchLike = () =>
  Promise.reject(new DOMException("This operation was aborted", "AbortError"));

/**
 * The wire answers (as the decisions route sends them) to the player-line call
 * of `playerLineInput()`: Lia greets Otávio (char_4) warmly. The score is the
 * level index (1.5, between 3 and 4 on the 2..10 ruler) with the legend echo.
 */
export const WIRE_ANSWERS = {
  act: {
    type: "choice",
    choice: "GREET",
    probabilities: { GREET: 0.92, CHAT: 0.08 },
    confidence: 0.9,
  },
  tone: { type: "choice", choice: "WARM", probabilities: { WARM: 0.8, NEUTRAL: 0.2 } },
  target: {
    type: "choice",
    choice: "char_4",
    probabilities: { char_1: 0.05, char_4: 0.95 },
    confidence: 0.93,
  },
  topicType: { type: "choice", choice: "PERSON", probabilities: { PERSON: 0.7, SMALL_TALK: 0.3 } },
  topicRef: { type: "choice", choice: "ref_1", probabilities: { ref_1: 0.9, NONE: 0.1 } },
  object: { type: "choice", choice: "NONE", probabilities: { NONE: 1 }, confidence: 1 },
  intensity: {
    type: "score",
    score: 1.5,
    legend: { "0": "2: barely there", "1": "3: mild", "2": "4: noticeable but calm" },
    probabilities: { "1": 0.5, "2": 0.5 },
    confidence: 0.4,
  },
  volume: { type: "choice", choice: "NORMAL", probabilities: { NORMAL: 1 }, confidence: 1 },
  isFalse: { type: "noul", noul: 0.02 },
  blamed: { type: "choice", choice: "NONE", probabilities: { NONE: 0.97, OTHER: 0.03 } },
} as const;

/** A successful reply of the decisions route with `answers`. */
export function decisionsReply(answers: unknown = WIRE_ANSWERS): Record<string, unknown> {
  return {
    model: "typesafe/jev-1.14-20261014",
    answers,
    usage: {
      input_tokens: 1500,
      output_tokens: 120,
      cost: 0.000068,
      is_byok: false,
      cost_details: { upstream_inference_cost: 0.000068 },
    },
    id: "gen-dec-test",
    provider: "TypeSafe",
  };
}
