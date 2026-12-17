import {
  ASSOCIATION_TAG_IDS,
  BP_MAX,
  CAST_MAX,
  MINUTES_PER_DAY,
  PLACE_IDS,
  WEATHER_IDS,
  castInputSchema,
  isSeed,
} from "@ai-fantasy/engine";
import { z } from "zod";

/** The premise route accepts text and a seed for any unspecified cast choices. */
export const premiseRequestSchema = z.strictObject({
  premise: z.string().refine((text) => text.trim().length > 0),
  characterLines: z.array(z.string().refine((line) => line.trim().length > 0)).max(CAST_MAX),
  castSeed: z.int().refine(isSeed),
});

/** The web request to translate a premise, before the user has approved a setup. */
export type PremiseRequest = z.output<typeof premiseRequestSchema>;

/** A SOM field and the confidence of its original choice, in basis points. */
export const premiseFlagSchema = z.strictObject({
  id: z.string(),
  confidence: z.int().min(0).max(BP_MAX),
});

/** A suggestion that should be called out during review. */
export type PremiseFlag = z.output<typeof premiseFlagSchema>;

/** The draft contains presets and presentation for the existing playground fields. */
export const premiseDraftSchema = z.strictObject({
  place: z.enum(PLACE_IDS),
  naturalTag: z.enum(ASSOCIATION_TAG_IDS).nullable(),
  weather: z.enum(WEATHER_IDS),
  startMinute: z
    .int()
    .min(0)
    .max(MINUTES_PER_DAY - 1),
  player: z
    .int()
    .min(0)
    .max(CAST_MAX - 1)
    .nullable(),
  cast: castInputSchema,
  lowConfidence: z.array(premiseFlagSchema),
});

/** A premise draft, ready to edit and submit through the normal review. */
export type PremiseDraft = z.output<typeof premiseDraftSchema>;

const calls = z.array(z.record(z.string(), z.json()));

/** Response of `POST /api/som/premise`, including the records for a later session. */
export const premiseResponseSchema = z.discriminatedUnion("outcome", [
  z.strictObject({ outcome: z.literal("DRAFT"), draft: premiseDraftSchema, records: calls }),
  z.strictObject({ outcome: z.literal("MANUAL"), message: z.string(), records: calls }),
]);

/** The content of a successful premise HTTP response, either a draft or manual mode. */
export type PremiseResponse = z.output<typeof premiseResponseSchema>;
