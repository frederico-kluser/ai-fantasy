/**
 * The recordings of real replies of the decisions route, written by
 * `npm run smoke:live -- --record` (ai-integration §8): the request sent and
 * the reply body, never the key or a header. The contract test replays each
 * reply through the adapter and the closed validation, with no network.
 */
import { readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

import type { Result } from "@ai-fantasy/engine";
import { z } from "zod";

import { validateAnswers, type AnswerError, type ReadAnswers } from "../src/answers.ts";
import { createDecisionsClient } from "../src/openrouter/decisions.ts";
import type { AiFailure } from "../src/ports.ts";
import { checkDecisionCall, type DecisionCall } from "../src/prompts/questions.ts";
import { FAKE_API_KEY, INSTANT, json, scriptedFetch } from "./openrouter.ts";

const FOLDER = new URL("./recordings/", import.meta.url);

const recordingSchema = z.object({
  language: z.enum(["en", "pt"]),
  line: z.string().min(1),
  request: z.object({
    state: z.json(),
    questions: z.unknown(),
    session_id: z.string().optional(),
  }),
  response: z.json(),
});

/** One recorded call: the call rebuilt from the request, and the reply as it came. */
export interface Recording {
  readonly name: string;
  readonly call: DecisionCall;
  readonly response: unknown;
}

function recordingOf(name: string): Recording {
  const text = readFileSync(fileURLToPath(new URL(name, FOLDER)), "utf8");
  const { request, response } = recordingSchema.parse(JSON.parse(text));
  const call = checkDecisionCall({
    state: request.state,
    questions: request.questions,
    sessionId: request.session_id,
  });
  if (!call.ok) {
    throw new Error(`the recording ${name} has an invalid call: ${call.error.path}`);
  }
  return { name, call: call.value, response };
}

/** Every recording, by file name. */
export const RECORDINGS: readonly Recording[] = readdirSync(fileURLToPath(FOLDER))
  .filter((name) => name.endsWith(".json"))
  .sort()
  .map(recordingOf);

/** Replays a recorded reply through the adapter, then validates its answers. */
export async function replay(
  recording: Recording,
): Promise<Result<ReadAnswers, AiFailure | AnswerError>> {
  const client = createDecisionsClient({
    ...INSTANT,
    fetch: scriptedFetch(json(200, recording.response)).fetch,
    apiKey: FAKE_API_KEY,
    model: "recorded",
    timeoutMs: 1000,
  });
  const reply = await client.decide(recording.call);
  return reply.ok ? validateAnswers(recording.call.questions, reply.value.answers) : reply;
}
