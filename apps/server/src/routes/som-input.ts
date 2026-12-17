/**
 * The body of `POST /api/som/player-line` (overview §5): a `PlayerLineInput` of
 * `@ai-fantasy/ai` in JSON, validated with Zod before anything reads it
 * (development-rules §4). Ids are engine ids (integers ≥ 0); names, the scene,
 * the facts and the descriptions are presentation and only go to the model.
 */
import { MAX_CHOICE_OPTIONS, MAX_SESSION_ID_LENGTH, type PlayerLineInput } from "@ai-fantasy/ai";
import { toCharacterId, topicSchema, type CharacterId } from "@ai-fantasy/engine";
import { z } from "zod";

/** Longest player line, in UTF-16 code units: a line, not a text. */
export const MAX_PLAYER_LINE_LENGTH = 1000;

/** Most people or topics in a list: the question adds 2 options and a choice takes 255. */
const MAX_LISTED = MAX_CHOICE_OPTIONS - 2;

const characterId = z.custom<CharacterId>(
  (value) => typeof value === "number" && toCharacterId(value).ok,
);
const text = z.string().min(1);

const person = z.strictObject({ id: characterId, name: text });

const bodySchema = z.strictObject({
  line: z
    .string()
    .max(MAX_PLAYER_LINE_LENGTH)
    .refine((line) => line.trim().length > 0),
  speaker: text,
  listeners: z.array(person).max(MAX_LISTED),
  scene: z.string(),
  knownFacts: z.array(z.string()),
  entities: z.array(z.strictObject({ description: text, topic: topicSchema })).max(MAX_LISTED),
  people: z.array(person).max(MAX_LISTED),
  sessionId: z.string().min(1).max(MAX_SESSION_ID_LENGTH).optional(),
});

/**
 * Reads the body of a player-line request. The line goes to the model as it
 * was typed (ai-integration §4.1): it is not trimmed, only refused when blank.
 *
 * @returns the input, or `undefined` when the body is not a valid one.
 */
export function playerLineInput(body: unknown): PlayerLineInput | undefined {
  const parsed = bodySchema.safeParse(body);
  if (!parsed.success) {
    return undefined;
  }
  const { sessionId, ...input } = parsed.data;
  return sessionId === undefined ? input : { ...input, sessionId };
}
