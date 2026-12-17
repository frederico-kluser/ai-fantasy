import { CONFIRMATION_THRESHOLD_BP, MAX_PLAYER_LINE_LENGTH } from "@ai-fantasy/ai";
import {
  ACT_IDS,
  BP_MAX,
  DAY_PHASES,
  actLabelSchema,
  topicSchema,
  type ActLabel,
  type CharacterId,
  type FactId,
} from "@ai-fantasy/engine";
import { z } from "zod";

const count = z.int().min(0);
// The schemas have already checked the ids before granting the brands.
const characterId = count.transform((id) => id as CharacterId);
const factId = count.transform((id) => id as FactId);
const jsonObject = z.record(z.string(), z.json());
/** The original model call or null for a fallback without a response record. */
export const playerLineCallRecordSchema = jsonObject.nullable();
const line = z
  .string()
  .max(MAX_PLAYER_LINE_LENGTH)
  .refine((value) => value.trim().length > 0);

/** Identifies the open session and the exact decision waiting for the player. */
export const playerInputPointSchema = z.strictObject({
  generation: count,
  step: count,
  player: characterId,
});

/** The decision a player line belongs to, independent of its content. */
export type PlayerInputPoint = z.infer<typeof playerInputPointSchema>;

const rememberedFact = z.strictObject({
  id: factId,
  description: z.string(),
  secret: z.boolean(),
  topic: topicSchema.nullable(),
  perspective: z.enum(["DIRECT", "FRAGMENT", "SEEN", "TOLD"]),
  people: z.array(characterId),
  offenders: z.array(characterId),
});

/** The model context projected by the worker while it waits for the player. */
export const playerInputContextSchema = z.strictObject({
  point: playerInputPointSchema,
  listeners: z.array(characterId),
  people: z.array(characterId),
  facts: z.array(rememberedFact),
  phase: z.enum(DAY_PHASES),
});

/** A player line's known people, facts and decision point. */
export type PlayerInputContext = z.infer<typeof playerInputContextSchema>;

const reading = z.strictObject({
  act: z.enum([...ACT_IDS, "OTHER"]),
  candidate: actLabelSchema.nullable(),
  confidence: count.max(BP_MAX),
  needsConfirmation: z.boolean(),
  gaps: z.array(z.enum(["TOPIC", "DESTINATION"])),
  answers: jsonObject,
});

/** A closed SOM interpretation as delivered by the local server. */
export type PlayerLineReading = z.infer<typeof reading>;

const readOutcome = z.strictObject({ outcome: z.literal("READ"), reading });
const menuOutcome = z.strictObject({
  outcome: z.literal("MENU"),
  failure: jsonObject,
  message: z.string(),
});

/** The interpretation or fallback apart from the model's call telemetry. */
export const playerLineOutcomeSchema = z.discriminatedUnion("outcome", [readOutcome, menuOutcome]);

/** Response of the player-line route, including a fallback the client can synthesize. */
export const playerLineResponseSchema = z.discriminatedUnion("outcome", [
  readOutcome.extend({ record: playerLineCallRecordSchema }),
  menuOutcome.extend({ record: playerLineCallRecordSchema }),
]);

/** The validated HTTP interpretation or the reason to offer the act menu. */
export type PlayerLineResponse = z.infer<typeof playerLineResponseSchema>;

/** The label allowed to proceed without confirmation, when the reading is complete. */
export function directCandidate(value: PlayerLineReading): ActLabel | null {
  const doubtful = value.needsConfirmation || value.confidence < CONFIRMATION_THRESHOLD_BP;
  return doubtful || value.gaps.length > 0 ? null : value.candidate;
}

/** The worker records the original line and answer against their exact decision. */
export const recordPlayerLineSchema = z.strictObject({
  point: playerInputPointSchema,
  line,
  response: playerLineResponseSchema,
});

/** A player line and its outcome, sent to the worker to record. */
export type RecordPlayerLine = z.infer<typeof recordPlayerLineSchema>;

/** A reference used when following a reading with a validated player act. */
export const playerLineReferenceSchema = z.strictObject({
  point: playerInputPointSchema,
  readingId: count,
});

/** The reference to the already recorded reading of this turn. */
export type PlayerLineReference = z.infer<typeof playerLineReferenceSchema>;

/** Presentation of an unchanged player-authored speech act. */
export const playerLinePresentationSchema = z.strictObject({ fact: factId, line });

/** The original player speech to display in place of an automatically voiced line. */
export type PlayerLinePresentation = z.infer<typeof playerLinePresentationSchema>;
