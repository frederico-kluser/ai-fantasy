/**
 * Helpers for the tests of the SOM route: a fake OpenRouter gateway (a scripted
 * `fetch`), the replies of the decisions route and a player line in a tavern.
 * They hold no assertions and no branches (testing-strategy §2).
 */
import type { FetchLike } from "@ai-fantasy/ai/openrouter";
import type { FastifyInstance } from "fastify";

import { LOCAL_HOST } from "./support.ts";

/** One request the fake gateway received. */
export interface GatewayCall {
  readonly url: string;
  readonly init: RequestInit;
}

/** A fake gateway: the n-th request gets the n-th scripted response. */
export interface FakeGateway {
  readonly fetch: FetchLike;
  readonly calls: GatewayCall[];
}

/** A fake gateway with these responses; a request beyond them fails as a network error. */
export function fakeGateway(...responses: readonly Response[]): FakeGateway {
  const calls: GatewayCall[] = [];
  const fetch: FetchLike = (url, init) => {
    calls.push({ url, init });
    const response = responses[calls.length - 1];
    return response === undefined
      ? Promise.reject(new TypeError("fetch failed: no scripted response"))
      : Promise.resolve(response);
  };
  return { fetch, calls };
}

/** A JSON response. */
export function jsonResponse(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json" },
  });
}

/** The adapter I/O of the route tests: no waits, no clock, a deadline that never fires. */
export const INSTANT_IO = {
  sleep: () => Promise.resolve(),
  deadline: () => new AbortController().signal,
  now: () => 0,
} as const;

/**
 * Lia speaks in a tavern; Otávio (4) and Bento (1) listen; she knows Cora (7).
 * The body of `POST /api/som/player-line`.
 */
export const PLAYER_LINE = {
  line: "Bom dia, Otávio!",
  speaker: "Lia",
  listeners: [
    { id: 4, name: "Otávio" },
    { id: 1, name: "Bento" },
  ],
  scene: "uma taverna à noite",
  knownFacts: ["Otávio deve dinheiro a Bento"],
  entities: [{ description: "Otávio", topic: { type: "PERSON", person: 4 } }],
  people: [{ id: 7, name: "Cora" }],
  sessionId: "campaign-1",
} as const;

/** A wire `choice` answer, certain unless the distribution says otherwise. */
function choice(option: string, probabilities: Record<string, number> = { [option]: 1 }) {
  return { type: "choice", choice: option, probabilities };
}

/** The wire answers to {@link PLAYER_LINE}: Lia greets Otávio warmly (act and target at 0.92). */
export function greeting(overrides: Record<string, unknown> = {}): Record<string, unknown> {
  return {
    act: choice("GREET", { GREET: 0.92, CHAT: 0.08 }),
    tone: choice("WARM"),
    target: choice("char_4", { char_4: 0.92, char_1: 0.08 }),
    topicType: choice("PERSON"),
    topicRef: choice("ref_1"),
    object: choice("NONE"),
    intensity: { type: "score", score: 2, probabilities: { "2": 1 }, legend: { "2": "4" } },
    volume: choice("NORMAL"),
    isFalse: { type: "noul", noul: 0.01 },
    blamed: choice("NONE"),
    ...overrides,
  };
}

/** A wire `choice` answer, for {@link greeting} overrides. */
export const wireChoice = choice;

/** A successful reply of the decisions route. */
export function decisionsReply(answers: Record<string, unknown> = greeting()): unknown {
  return {
    model: "typesafe/jev-1.14-20261014",
    answers,
    usage: { input_tokens: 1400, output_tokens: 110, cost: 0.00006 },
    id: "gen-dec-test",
    provider: "TypeSafe",
  };
}

/** Posts `body` to the SOM route from the local site. */
export async function postPlayerLine(app: FastifyInstance, body: unknown = PLAYER_LINE) {
  return app.inject({
    method: "POST",
    url: "/api/som/player-line",
    headers: { host: LOCAL_HOST, "content-type": "application/json" },
    payload: JSON.stringify(body),
  });
}
