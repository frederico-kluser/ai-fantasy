/**
 * The test mode of the server (`AI_MODE=fake`; overview §5.5, testing-strategy
 * §10): the real decisions adapter runs over this transport, which answers
 * inside the process, needs no key and never touches the network.
 *
 * Every player line reads as a warm greeting to the first listener (the lowest
 * id; nobody when there is none), on small talk, said at normal volume. A line
 * that ends in "?" reads with doubt (act at 0.55, confidence 5500 bp: the
 * "understood as" tag shows); any other line reads with confidence (0.9, 9000
 * bp: the act goes straight to the engine). The E2E uses both paths.
 */
import type { ApiKey, FetchLike } from "@ai-fantasy/ai/openrouter";
import { z } from "zod";

/** The model id the test mode asks for and reports. */
export const TEST_MODE_MODEL = "fake";

/** A stand-in key: the fake transport ignores it, and the real key is never used. */
export const TEST_MODE_KEY: ApiKey = { reveal: () => "test-mode-key" };

const playerLineCall = z.object({
  state: z.object({ line: z.string() }),
  questions: z.object({ target: z.object({ criteria: z.record(z.string(), z.unknown()) }) }),
});

type Distribution = Readonly<Record<string, number>>;

function choice(option: string, probabilities: Distribution = { [option]: 1 }) {
  const confidence = Math.max(...Object.values(probabilities));
  return { type: "choice", choice: option, probabilities, confidence };
}

/** The first listener among the `target` options (they come by increasing id). */
function firstListener(criteria: Readonly<Record<string, unknown>>): string {
  return Object.keys(criteria).find((key) => key.startsWith("char_")) ?? "NOBODY";
}

/** The wire answers to a player-line call (the score as the index of the level). */
function answers(line: string, listener: string) {
  const act = line.trimEnd().endsWith("?")
    ? { GREET: 0.55, CHAT: 0.45 }
    : { GREET: 0.9, CHAT: 0.1 };
  return {
    act: choice("GREET", act),
    tone: choice("WARM"),
    target: choice(listener, { [listener]: 0.9 }),
    topicType: choice("SMALL_TALK"),
    topicRef: choice("NONE"),
    object: choice("NONE"),
    intensity: { type: "score", score: 2, probabilities: { "2": 1 }, confidence: 1 },
    volume: choice("NORMAL"),
    isFalse: { type: "noul", noul: 0 },
    blamed: choice("NONE"),
  };
}

function bodyOf(init: RequestInit): unknown {
  try {
    return typeof init.body === "string" ? JSON.parse(init.body) : undefined;
  } catch {
    return undefined;
  }
}

/**
 * The fake decisions route of the test mode: answers a player-line call by the
 * rule above, and anything else with 400.
 */
export const testModeFetch: FetchLike = (_url, init) => {
  const call = playerLineCall.safeParse(bodyOf(init));
  if (!call.success) {
    const error = { code: 400, message: "the test mode reads only player-line calls" };
    return Promise.resolve(Response.json({ error }, { status: 400 }));
  }
  const { state, questions } = call.data;
  return Promise.resolve(
    Response.json({
      model: TEST_MODE_MODEL,
      answers: answers(state.line, firstListener(questions.target.criteria)),
      usage: { input_tokens: 0, output_tokens: 0, cost: 0 },
    }),
  );
};
