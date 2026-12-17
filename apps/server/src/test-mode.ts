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
import { decisionCallSchema, type Question } from "@ai-fantasy/ai";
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

const premiseCall = z.object({
  state: z.object({ premise: z.string() }),
  questions: decisionCallSchema.shape.questions,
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

const PREMISE_CHOICES: Readonly<Record<string, string>> = {
  place: "social_interior",
  weather: "rain",
  naturalTag: "NONE",
  dayPhase: "EVENING",
  characterCount: "2",
  drive1: "NONE",
  drive2: "NONE",
  association: "NONE",
  bond: "acquaintances",
  event1: "NONE",
  event2: "NONE",
};

function premiseAnswer(id: string, question: Question): unknown {
  if (question.type === "noul") {
    return { type: "noul", noul: 0 };
  }
  if (question.type === "score") {
    return { type: "score", score: 0, probabilities: { "0": 1 } };
  }
  const field = id.split(/[._]/u).at(-1) ?? id;
  const preferred = PREMISE_CHOICES[field] ?? "";
  const option = Object.hasOwn(question.criteria, preferred)
    ? preferred
    : (Object.keys(question.criteria)[0] ?? "");
  if (id === "weather" && option === "rain" && Object.hasOwn(question.criteria, "clear")) {
    return choice(option, { rain: 0.6, clear: 0.4 });
  }
  return choice(option);
}

function fakeAnswers(body: unknown): Readonly<Record<string, unknown>> | undefined {
  const player = playerLineCall.safeParse(body);
  if (player.success) {
    return answers(player.data.state.line, firstListener(player.data.questions.target.criteria));
  }
  const premise = premiseCall.safeParse(body);
  return premise.success
    ? Object.fromEntries(
        Object.entries(premise.data.questions).map(([id, question]) => [
          id,
          premiseAnswer(id, question),
        ]),
      )
    : undefined;
}

/**
 * The fake decisions route of the test mode: warm greetings and a rainy
 * premise with low confidence in the weather.
 */
export const testModeFetch: FetchLike = (_url, init) => {
  const reply = fakeAnswers(bodyOf(init));
  if (reply === undefined) {
    const error = { code: 400, message: "unrecognized decision call in the test mode" };
    return Promise.resolve(Response.json({ error }, { status: 400 }));
  }
  return Promise.resolve(
    Response.json({
      model: TEST_MODE_MODEL,
      answers: reply,
      usage: { input_tokens: 0, output_tokens: 0, cost: 0 },
    }),
  );
};
