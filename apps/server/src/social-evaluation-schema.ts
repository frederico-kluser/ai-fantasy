/** Wire schemas confined to the typed social evaluation pilot. */
import { decisionCallSchema, validateAnswers, type Question, type JsonValue } from "@ai-fantasy/ai";
import { neutralAnswers } from "@ai-fantasy/ai/openrouter";
import { z } from "zod";

import { SOCIAL_DECISION_PROFILE } from "./config.ts";

const QUESTION_ID = /^[A-Za-z0-9_-]{1,64}$/u;
const evidence = z.strictObject({ contexto: z.string().max(4000), trecho: z.string().max(4000) });
const questions = decisionCallSchema.shape.questions.refine((map) =>
  Object.keys(map).every((id) => QUESTION_ID.test(id)),
);

/** Only the model, public synthetic evidence and typed questions cross the bridge. */
export const evaluationRequest = z.strictObject({
  model: z.literal(SOCIAL_DECISION_PROFILE.model),
  state: evidence,
  questions,
  session_id: z.string().min(1).max(256).optional(),
});

export type EvaluationRequest = z.output<typeof evaluationRequest>;

const envelope = z.object({
  model: z.enum(SOCIAL_DECISION_PROFILE.revisions),
  answers: z.record(z.string(), z.json()),
  provider: z.string().optional(),
  truncated: z.literal(false).optional(),
  id: z.string().optional(),
  usage: z.looseObject({
    cost: z.number().nonnegative(),
    input_tokens: z.int().nonnegative(),
    output_tokens: z.int().nonnegative(),
  }),
});

function evaluatedAnswer(q: Question, answer: JsonValue) {
  const refusal = z.strictObject({ type: z.literal("refusal") }).safeParse(answer);
  return refusal.success || validateAnswers({ probe: q }, neutralAnswers({ probe: answer })).ok;
}

const receipt = z.object({
  id: z.string().optional(),
  model: z.string().optional(),
  provider: z.string().optional(),
  usage: envelope.shape.usage.optional(),
});

/** Reads available receipt fields even when the answers fail validation. */
export function observedReceipt(payload: unknown) {
  const parsed = receipt.safeParse(payload);
  return parsed.success ? parsed.data : undefined;
}

/** Checks each question, allowing explicit refusals and missing distributions. */
export function parseEvaluationReply(payload: unknown, expected: z.output<typeof questions>) {
  const checked = envelope.safeParse(payload);
  if (
    !checked.success ||
    Object.keys(checked.data.answers).length !== Object.keys(expected).length
  ) {
    return null;
  }
  const valid = Object.entries(expected).every(([id, question]) => {
    const answer = checked.data.answers[id];
    return answer !== undefined && evaluatedAnswer(question, answer);
  });
  return valid ? checked.data : null;
}
