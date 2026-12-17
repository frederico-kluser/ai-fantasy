/** Data shared by the browser, text route and session presentation (ai-integration §5 and §6). */
import { ACT_IDS, TONE_IDS } from "@ai-fantasy/engine";
import { z } from "zod";

import type { ModelCallRecord } from "../record.ts";
import { AI_ROLES } from "../roles.ts";

const words = z.string();
const wordList = z.array(words);
const count = z.int().nonnegative();
const charge = z.number().nonnegative();
const line = z.strictObject({ fala: words, gesto: words });

/** The number-free context sent to the model. */
export const stagingPackageSchema = z.strictObject({
  premise: words,
  scene: z.strictObject({ place: words, time: words, weather: words }),
  speaker: z.strictObject({
    name: words,
    age: words,
    archetype: words,
    register: words,
    traits: wordList.max(3),
    emotions: wordList.max(3),
    needs: wordList.max(3),
    signals: wordList,
  }),
  listeners: z.array(z.strictObject({ name: words, bond: wordList, impression: wordList })),
  act: z.strictObject({
    act: words,
    tone: words,
    intensity: words,
    topic: words,
    volume: words,
    outcome: words.nullable(),
    lie: z.boolean(),
  }),
  knownFacts: z
    .array(
      z.strictObject({ description: words, perspective: words, recall: words, people: wordList }),
    )
    .max(12),
  recentLines: z.array(z.strictObject({ name: words, ...line.shape })).max(8),
  rules: wordList.min(1).max(3),
});

/** A staging package ready for the system and user messages. */
export type StagingPackage = z.output<typeof stagingPackageSchema>;

/** This envelope stays on the local server. Only its package goes to the text model. */
export const textRenderRequestSchema = z.strictObject({
  conversationId: z.string().regex(/^[a-z0-9][a-z0-9-]{0,63}$/u),
  fact: count,
  package: stagingPackageSchema,
  knownNames: wordList,
  fallback: z.strictObject({
    act: z.enum(ACT_IDS),
    tone: z.enum(TONE_IDS),
    target: words.nullable(),
  }),
  spentUsd: charge.default(0),
});

/** Validated request for a staging service. */
export type TextRenderRequest = z.output<typeof textRenderRequestSchema>;

const failure = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("TIMEOUT") }),
  z.strictObject({ kind: z.literal("HTTP_TERMINAL"), status: count, message: words }),
  z.strictObject({ kind: z.literal("HTTP_RETRIES_EXHAUSTED"), status: count, attempts: count }),
  z.strictObject({ kind: z.literal("NETWORK"), message: words }),
  z.strictObject({ kind: z.literal("INVALID_RESPONSE"), message: words }),
  z.strictObject({ kind: z.literal("REFUSED"), message: words }),
  z.strictObject({ kind: z.literal("MISSING_KEY") }),
  z.strictObject({ kind: z.literal("BUDGET_EXCEEDED") }),
]);

const attempt: z.ZodType<ModelCallRecord> = z.strictObject({
  role: z.enum(AI_ROLES),
  model: words,
  modelResolved: words.nullable(),
  promptVersion: words,
  request: z.json(),
  response: z.json().nullable(),
  status: count.nullable(),
  attempts: count,
  latencyMs: count,
  costUsd: charge.nullable(),
  inputTokens: count.nullable(),
  outputTokens: count.nullable(),
  failure: failure.nullable(),
});

const lineProblem = z.strictObject({
  code: z.enum(["SCHEMA", "EMPTY", "TOO_LONG", "MECHANICS", "UNKNOWN_NAME"]),
  detail: words,
});

/** The text route's validated response, including what was billed for this render. */
export const textRenderResultSchema = z.strictObject({
  fact: count,
  line,
  outcome: z.enum(["MODEL", "FALLBACK"]),
  reason: words.nullable(),
  cached: z.boolean(),
  budgetExceeded: z.boolean(),
  possibleInventedFact: z.boolean(),
  attempts: z.array(attempt).max(2),
  validation: z.array(lineProblem.nullable()).max(2),
  costUsd: charge,
});

/** A model or alternative presentation returned by the local route. */
export type TextRenderResult = z.output<typeof textRenderResultSchema>;

/** The completed presentation attached to its fact in the JSONL session. */
export const textRenderRecordSchema = textRenderResultSchema.extend({
  kind: z.literal("TEXT_RENDER"),
  package: stagingPackageSchema,
  displayLatencyMs: count,
});

/** A recorded presentation, also used by replay, the inspector and evaluation. */
export type TextRenderRecord = z.output<typeof textRenderRecordSchema>;
