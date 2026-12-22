/** Frozen input vocabulary and saved private emotion profile (PSI-03). */
import { z } from "zod";

import { EMOTION_BASELINE_MAX } from "../domain/constants.ts";
import { BP_SCALE } from "../domain/math.ts";
import { EMOTION_IDS, type EmotionId } from "../presets/emotions.ts";
import type { DeepReadonly } from "../presets/primitives.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import type { VillageEpisodeIndex } from "./episodes.ts";

type Reaction = readonly [emotion: EmotionId, direction: -1 | 1, pressure: -1 | 0 | 1];

/** Perceived signals, never the true cause or an intention hidden in the archive. */
export const REACTIONS = {
  THREAT: ["fear", 1, 1],
  OFFENSE: ["anger", 1, 1],
  LOSS: ["sadness", 1, 1],
  REVULSION: ["disgust", 1, 1],
  EXPOSURE: ["shame", 1, 1],
  REMORSE: ["guilt", 1, 1],
  EXCLUSION: ["jealousy", 1, 1],
  SAFETY: ["fear", -1, -1],
  REPAIR: ["anger", -1, -1],
  GAIN: ["joy", 1, -1],
  SURPRISE: ["surprise", 1, 0],
  IDLE: ["boredom", 1, 0],
} as const satisfies Readonly<Record<string, Reaction>>;

/** A typed appraisal document is resolved against the authorized episode index. */
export interface VillageAppraisalBatch {
  readonly episodes: VillageEpisodeIndex;
  readonly document: unknown;
}

/** Explicit refusal of invalid input before a changed continuation can escape. */
export interface VillageEmotionError {
  readonly code:
    "INVALID_EMOTION_STATE" | "INVALID_APPRAISAL" | "INVALID_CALENDAR" | "INVALID_JUSTICE_CONTROL";
}

/** No integer difference up to 10,000 survives fourteen half-lives. */
export const PERIOD_DIVISORS = [
  1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192,
] as const;
export const HALF_LIVES = PERIOD_DIVISORS.length;
/** Pressure has the slowest recovery, in units of half an effective second. */
export const PRESSURE_HALF_LIFE = 2 * SECONDS_PER_DAY;
export const MAX_AGE = HALF_LIVES * PRESSURE_HALF_LIFE;

const unit = z.int().min(0);
const bp = unit.max(BP_SCALE).transform((value) => value + 0);
const baseline = unit.max(EMOTION_BASELINE_MAX).transform((value) => value + 0);
const signal = z.enum(Object.keys(REACTIONS) as (keyof typeof REACTIONS)[]);
const alias = z.int().positive();

export const openingSchema = z.strictObject({
  formatVersion: z.literal(1),
  baselines: z.partialRecord(z.enum(EMOTION_IDS), baseline),
});

export const batchSchema = z.strictObject({
  formatVersion: z.literal(1),
  resident: unit,
  at: unit,
  appraisals: z
    .array(
      z.strictObject({
        alias,
        signal,
        baselineShift: z.int().min(-EMOTION_BASELINE_MAX).max(EMOTION_BASELINE_MAX).default(0),
      }),
    )
    .min(1),
});

const cause = z.strictObject({ alias, signal, person: unit.nullable() });
const track = z.strictObject({
  level: bp,
  base: baseline,
  changedAt: unit,
  age: unit.max(MAX_AGE),
  causes: z.array(cause),
});

export const stateSchema = z.strictObject({
  formatVersion: z.literal(1),
  resident: unit,
  at: unit,
  lastBatchAt: unit.nullable(),
  tracks: z.record(z.enum(EMOTION_IDS), track),
  pressure: track,
});

export const justiceSchema = z.strictObject({
  formatVersion: z.literal(1),
  deficit: bp,
  remainderSeconds: unit.max(SECONDS_PER_DAY - 1),
});

/** A personal reference resolves only in the saved resident's history at changedAt. */
export type EmotionCause = DeepReadonly<z.output<typeof cause>>;
/** A fixed reference point. Only age changes until the next effective cause. */
export type EmotionTrack = DeepReadonly<z.output<typeof track>>;
/** Versioned private continuation. The coordinator keeps the body in VID-02. */
export type VillageEmotionState = DeepReadonly<z.output<typeof stateSchema>>;
/** Standalone control for the inherited justice drive's daily integer reduction. */
export type VillageJusticeControl = Readonly<z.output<typeof justiceSchema>>;

/** Build a complete catalogue in the engine's stable emotion order. */
export function emotionMap<T>(value: (key: EmotionId) => T): Record<EmotionId, T> {
  return {
    joy: value("joy"),
    sadness: value("sadness"),
    fear: value("fear"),
    anger: value("anger"),
    disgust: value("disgust"),
    surprise: value("surprise"),
    shame: value("shame"),
    guilt: value("guilt"),
    jealousy: value("jealousy"),
    boredom: value("boredom"),
  };
}
