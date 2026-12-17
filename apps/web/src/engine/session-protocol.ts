/** The saved presentation and the worker's read, archive and replay messages. */
import {
  AGE_BANDS,
  ASSOCIATION_TAG_IDS,
  CAST_MAX,
  CHARACTER_ARCHETYPE_IDS,
  PLACE_IDS,
  SPEECH_REGISTERS,
  WEATHER_IDS,
  campaignSchema,
  sceneSetupSchema,
  sliceSetupSchema,
  timeGapSchema,
  type CampaignState,
} from "@ai-fantasy/engine";
import { z } from "zod";

import { evaluationSchema } from "../evaluation/ratings.ts";
import { inspectionSchema } from "../inspector/schema.ts";
import { sceneStartSchema } from "./scene-protocol.ts";

const count = z.int().min(0);
const carriedCampaignSchema: z.ZodType<CampaignState> = campaignSchema;

const identitySchema = z.strictObject({
  id: count,
  name: z.string(),
  pronouns: z.string().optional(),
  description: z.string().optional(),
  role: z.string().optional(),
  archetype: z.enum(CHARACTER_ARCHETYPE_IDS).nullable().optional(),
  ageBand: z.enum(AGE_BANDS).optional(),
  speechRegister: z.enum(SPEECH_REGISTERS).optional(),
});

const transcriptSchema = z.strictObject({
  id: z.string(),
  step: count,
  tick: count,
  speaker: z.string().nullable(),
  fala: z.string(),
  gesto: z.string(),
});

/** Versioned display data saved beside the original inputs, outside their hash. */
export const scenePresentationSchema = z.strictObject({
  formatVersion: z.literal(1),
  cast: z.array(identitySchema).min(1).max(CAST_MAX),
  premise: z.string().optional(),
  transcript: z.array(transcriptSchema),
  evaluation: evaluationSchema.optional(),
});

/** The typed display data packed into an archive. */
export type ScenePresentation = z.infer<typeof scenePresentationSchema>;

/** The settings shared by an initial scene and a continuing slice. */
const settingSchema = z.strictObject({
  seeds: sceneSetupSchema.shape.seeds,
  place: z.enum(PLACE_IDS),
  grid: z.enum(PLACE_IDS),
  naturalTag: z.enum(ASSOCIATION_TAG_IDS).nullable(),
  weather: z.enum(WEATHER_IDS),
  startMinute: sceneSetupSchema.shape.startMinute,
  player: count.nullable(),
});

/** The setting presented by the site, with both seeds visible. */
export type SceneSetting = z.infer<typeof settingSchema>;

const managedSceneSchema = z.strictObject({
  ...sceneStartSchema.shape,
  setup: settingSchema,
  display: scenePresentationSchema,
  slice: z.int().positive(),
  continuation: z.boolean(),
  lastStep: count.nullable(),
  budgetExceeded: z.boolean(),
});

/** A scene opened by one of the session operations. */
export type ManagedScene = z.infer<typeof managedSceneSchema>;

/** Session actions sent over the same engine-worker port as ordinary steps. */
export const sceneCommandSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("inspect") }),
  z.strictObject({ kind: z.literal("archive"), display: scenePresentationSchema }),
  z.strictObject({
    kind: z.literal("load"),
    text: z.string(),
    mode: z.enum(["RESUME", "REPLAY"]),
  }),
  z.strictObject({ kind: z.literal("next") }),
  z.strictObject({ kind: z.literal("seek"), step: count }),
  z.strictObject({ kind: z.literal("fork"), step: count, display: scenePresentationSchema }),
  z.strictObject({
    kind: z.literal("continue"),
    gap: timeGapSchema,
    settings: sliceSetupSchema,
    seed: sceneSetupSchema.shape.seeds.shape.sceneSeed,
    display: scenePresentationSchema,
  }),
  z.strictObject({
    kind: z.literal("restart"),
    seeds: sceneSetupSchema.shape.seeds,
    display: scenePresentationSchema,
  }),
]);

/** A checked command of the session worker. */
export type SceneCommand = z.input<typeof sceneCommandSchema>;

/** A command whose input has already passed the worker schema. */
export type CheckedSceneCommand = z.output<typeof sceneCommandSchema>;

/** Message values of the session worker. */
export const sceneResultSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("inspection"), inspection: inspectionSchema }),
  z.strictObject({
    kind: z.literal("archived"),
    text: z.string(),
    campaign: carriedCampaignSchema.nullable(),
  }),
  z.strictObject({ kind: z.literal("opened"), scene: managedSceneSchema }),
]);

/** A result of a session command. */
export type SceneResult = z.output<typeof sceneResultSchema>;
