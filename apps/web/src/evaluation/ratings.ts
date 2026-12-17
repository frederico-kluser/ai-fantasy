/** The rubric stored with the slice presentation (evaluation §3). */
import { z } from "zod";

import type { TranscriptEntry } from "../scene/transcript.ts";
import type { SceneData } from "../scene/useSceneRun.ts";

const score = z.int().min(1).max(5);

/** A completed rubric for one spoken line. */
export const lineRatingSchema = z.strictObject({
  id: z.string().min(1),
  natural: score,
  human: score,
  coherent: z.boolean(),
  invented: z.boolean(),
  comment: z.string(),
});

/** The two ratings for the slice as a whole. */
export const sceneRatingSchema = z.strictObject({
  interest: score,
  consequences: score,
});

/** The ratings, versioned independently of the engine state and its log. */
export const evaluationSchema = z
  .strictObject({
    formatVersion: z.literal(1),
    blind: z.boolean(),
    lines: z.array(lineRatingSchema),
    scene: sceneRatingSchema.nullable(),
  })
  .refine(({ lines }) => new Set(lines.map(({ id }) => id)).size === lines.length, {
    path: ["lines"],
    error: "Cada fala admite uma rubrica.",
  });

/** One line's ratings and optional comment. */
export type LineRating = z.infer<typeof lineRatingSchema>;
/** The completed ratings for a slice. */
export type SceneRating = z.infer<typeof sceneRatingSchema>;
/** Presentation metadata from the rating form. */
export type Evaluation = z.infer<typeof evaluationSchema>;

/** Defaults for a slice that has never been rated. */
export function blankRatings(): Evaluation {
  return { formatVersion: 1, blind: false, lines: [], scene: null };
}

/** Only spoken lines belong to the per-line rubric. */
export function spokenLines(transcript: readonly TranscriptEntry[]): TranscriptEntry[] {
  return transcript.filter((entry) => entry.speaker !== null && entry.fala.trim().length > 0);
}

/** Whether a blind assessment still needs notes before inspection can open. */
export function inspectionLocked(
  ratings: Pick<Evaluation, "blind" | "scene"> & { readonly lines: readonly LineRating[] },
  spokenIds: readonly string[],
  ended: boolean,
): boolean {
  const rated = new Set(ratings.lines.map(({ id }) => id));
  return (
    ratings.blind && (!ended || ratings.scene === null || spokenIds.some((id) => !rated.has(id)))
  );
}

/** Whether this presentation is still under blind assessment. */
export function awaitingRubric(scene: SceneData): boolean {
  const { evaluation, transcript, view } = scene;
  return (
    evaluation !== undefined &&
    inspectionLocked(
      evaluation,
      spokenLines(transcript).map(({ id }) => id),
      view.ended !== null,
    )
  );
}
