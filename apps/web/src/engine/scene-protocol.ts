/**
 * The scene projections sent to the site (overview §6.2). The worker keeps
 * the session and sends the grid once, then the view and ordered presentation events.
 */
import { textRenderRequestSchema } from "@ai-fantasy/ai";
import {
  ACT_IDS,
  CELL_TYPES,
  GRID_MAX,
  actLabelSchema,
  topicSchema,
  type CharacterId,
  type FactId,
  type Grid,
} from "@ai-fantasy/engine";
import { z } from "zod";

import { playerInputContextSchema, playerLinePresentationSchema } from "./player-line-protocol.ts";

const count = z.int().min(0);
// Both brands use the safe nonnegative integers just checked by the schema.
const characterId = count.transform((id) => id as CharacterId);
const factId = count.transform((id) => id as FactId);
const side = z.int().min(1).max(GRID_MAX);

const gridSchema: z.ZodType<Grid> = z
  .strictObject({
    width: side,
    height: side,
    cells: z.array(z.enum(CELL_TYPES)),
    exits: z.array(z.boolean()),
    roofed: z.array(z.boolean()),
  })
  .refine(({ width, height, cells, exits, roofed }) => {
    const area = width * height;
    return cells.length === area && exits.length === area && roofed.length === area;
  }, "As células e as marcas devem cobrir toda a grade.");

const menuSchema = z.strictObject({
  facts: z.array(
    z.strictObject({
      id: factId,
      description: z.string(),
      secret: z.boolean(),
      topic: topicSchema.nullable(),
    }),
  ),
  obligations: z.array(
    z.strictObject({
      fact: factId,
      creditor: characterId,
      act: z.enum(ACT_IDS),
      topic: topicSchema,
    }),
  ),
});

const sceneViewSchema = z.strictObject({
  tick: count,
  steps: count,
  hash: z.string().regex(/^[0-9a-f]{16}$/),
  characters: z.array(z.strictObject({ id: characterId, cell: count })),
  player: z
    .strictObject({
      id: characterId,
      mode: z.enum(["MANUAL", "AUTO"]),
      awaiting: z.boolean(),
      leaving: z.boolean(),
    })
    .nullable(),
  ended: z.enum(["ALONE", "SILENCE"]).nullable(),
  menu: menuSchema.nullable(),
  playerInput: playerInputContextSchema.optional(),
});

/** Validates the part of a logged event that the scene presents. */
export const presentationEventSchema = z.discriminatedUnion("kind", [
  z.object({
    kind: z.literal("ActResolved"),
    tick: count,
    fact: factId,
    author: characterId,
    label: actLabelSchema,
  }),
  z.object({ kind: z.literal("CharacterLeft"), tick: count, character: characterId }),
]);

/** The opening view and the grid shared by the whole slice. */
export const sceneStartSchema = z.strictObject({ grid: gridSchema, view: sceneViewSchema });

/** The next view and the presentation events of a completed step. */
export const sceneUpdateSchema = z.strictObject({
  view: sceneViewSchema,
  events: z.array(presentationEventSchema),
  playerLine: playerLinePresentationSchema.optional(),
  staging: textRenderRequestSchema.nullable().optional(),
});

/** The opening view and the grid shared by the whole slice. */
export type SceneStart = z.infer<typeof sceneStartSchema>;
/** The next view and the presentation events of a completed step. */
export type SceneUpdate = z.infer<typeof sceneUpdateSchema>;
/** The changing part of the scene shown by the site. */
export type SceneView = z.infer<typeof sceneViewSchema>;
/** The act and exit events shown in the transcript. */
export type PresentationEvent = z.infer<typeof presentationEventSchema>;
/** Known facts and pending answers available to the player in the act menu. */
export type PlayerMenu = z.infer<typeof menuSchema>;
