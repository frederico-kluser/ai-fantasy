/**
 * The inputs of the engine (overview §3.2, simulation-model §16 step 1) and
 * their schema. They come from outside (the site, the SOM reading, a recorded
 * session), so `engineInputSchema` checks their shape before `step` sees them,
 * and a label only becomes an act through `validateAct` (invariant 10).
 */
import { z } from "zod";

import type { ActLabel, Topic } from "../acts/label.ts";
import type { CharacterId, FactId, ThingId } from "../domain/ids.ts";
import { ACT_IDS } from "../presets/acts.ts";
import { BOND_AXIS_IDS } from "../presets/bonds.ts";
import { EMOTION_IDS } from "../presets/emotions.ts";
import { bpSchema } from "../presets/primitives.ts";
import { REQUEST_OBJECT_IDS } from "../presets/request-objects.ts";
import { ASSOCIATION_TAG_IDS } from "../presets/tags.ts";
import { TONE_IDS } from "../presets/tones.ts";
import type { DrawSelector } from "../rng/drawer.ts";
import { VOLUMES } from "../space/hearing.ts";

/** Who controls the player's character (simulation-model §11); NPCs are always `AUTO`. */
export type ControlMode = "MANUAL" | "AUTO";

/** How draws resolve (simulation-model §15). */
export type DrawModeInput = "NORMAL" | "MOST_LIKELY";

/**
 * An input of `step` (overview §3.2): the act of the player awaited, the player
 * taking the turn, the player's control mode, a forced draw or the draw mode.
 */
export type EngineInput =
  | { readonly kind: "PLAYER_ACT"; readonly act: ActLabel }
  | { readonly kind: "TAKE_TURN"; readonly characterId: CharacterId }
  | { readonly kind: "SET_CONTROL"; readonly characterId: CharacterId; readonly mode: ControlMode }
  | { readonly kind: "FORCE_DRAW"; readonly selector: DrawSelector; readonly outcome: number }
  | { readonly kind: "SET_DRAW_MODE"; readonly mode: DrawModeInput };

/** The kinds of input, in the order of simulation-model §16 step 1. */
export const INPUT_KINDS = [
  "PLAYER_ACT",
  "TAKE_TURN",
  "SET_CONTROL",
  "FORCE_DRAW",
  "SET_DRAW_MODE",
] as const;

// Each id below is a safe integer ≥ 0 just checked by the schema: the brand is earned.
/** A safe integer character id from serialized data. */
export const characterIdSchema = z
  .int()
  .min(0)
  .transform((value) => (value + 0) as CharacterId);
/** A safe integer fact id from serialized data. */
export const factIdSchema = z
  .int()
  .min(0)
  .transform((value) => (value + 0) as FactId);
/** A safe integer thing id from serialized data. */
export const thingIdSchema = z
  .int()
  .min(0)
  .transform((value) => (value + 0) as ThingId);

const feelingSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("EMOTION"), emotion: z.enum(EMOTION_IDS) }),
  z.strictObject({ kind: z.literal("BOND"), axis: z.enum(BOND_AXIS_IDS) }),
]);

/** The schema of a topic (dialogue-acts §4). */
export const topicSchema: z.ZodType<Topic> = z.discriminatedUnion("type", [
  z.strictObject({ type: z.literal("PERSON"), person: characterIdSchema }),
  z.strictObject({ type: z.literal("THING"), thing: thingIdSchema }),
  z.strictObject({
    type: z.literal("PLACE"),
    place: z.enum([...ASSOCIATION_TAG_IDS, "SCENE"]),
  }),
  z.strictObject({ type: z.enum(["EVENT", "SECRET", "RUMOR"]), fact: factIdSchema }),
  z.strictObject({ type: z.literal("FEELING"), feeling: feelingSchema }),
  z.strictObject({ type: z.literal("SMALL_TALK") }),
  z.strictObject({ type: z.literal("NONE") }),
]);

const rawLabelSchema = z.strictObject({
  act: z.enum(ACT_IDS),
  tone: z.enum(TONE_IDS),
  targets: z.union([z.literal("GROUP"), z.array(characterIdSchema)]),
  topic: topicSchema,
  intensity: bpSchema,
  volume: z.enum(VOLUMES),
  isFalse: z.boolean(),
  object: z.enum(REQUEST_OBJECT_IDS).optional(),
  destination: z.int().min(0).optional(),
  blamed: characterIdSchema.optional(),
});

/** The label without the optional fields left `undefined` (they are absent in an `ActLabel`). */
function toLabel(raw: z.output<typeof rawLabelSchema>): ActLabel {
  const { object, destination, blamed, ...label } = raw;
  return {
    ...label,
    ...(object === undefined ? {} : { object }),
    ...(destination === undefined ? {} : { destination }),
    ...(blamed === undefined ? {} : { blamed }),
  };
}

/**
 * The schema of an act label (dialogue-acts §1): its shape only. Whether the
 * act is possible here (targets present and in reach, topics, references) is
 * `validateAct`'s job, run by `step`.
 */
export const actLabelSchema: z.ZodType<ActLabel> = rawLabelSchema.transform(toLabel);

/** A draw purpose: `SCREAMING_SNAKE_CASE`, as the drawer requires (simulation-model §15). */
const PURPOSE = /^[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)*$/;

const drawSelectorSchema: z.ZodType<DrawSelector> = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("SEQ"), seq: z.int().min(0) }),
  z
    .strictObject({
      kind: z.literal("PURPOSE"),
      purpose: z.string().regex(PURPOSE),
      target: characterIdSchema.optional(),
    })
    .transform(({ target, ...selector }) =>
      target === undefined ? selector : { ...selector, target },
    ),
]);

const controlSchema = z.enum(["MANUAL", "AUTO"]);

/** The schema of an input of `step` (see {@link EngineInput}). */
export const engineInputSchema: z.ZodType<EngineInput> = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("PLAYER_ACT"), act: actLabelSchema }),
  z.strictObject({ kind: z.literal("TAKE_TURN"), characterId: characterIdSchema }),
  z.strictObject({
    kind: z.literal("SET_CONTROL"),
    characterId: characterIdSchema,
    mode: controlSchema,
  }),
  z.strictObject({
    kind: z.literal("FORCE_DRAW"),
    selector: drawSelectorSchema,
    outcome: z.int().min(0),
  }),
  z.strictObject({ kind: z.literal("SET_DRAW_MODE"), mode: z.enum(["NORMAL", "MOST_LIKELY"]) }),
]);
