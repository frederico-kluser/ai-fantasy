/** Private long-term emotional recovery and a separate public cue (ADR 0057). */
import { EMOTION_BASELINE_MAX, URGENT } from "../domain/constants.ts";
import { BP_SCALE, clampInt, div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { EMOTION_IDS, type EmotionId } from "../presets/emotions.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import {
  HALF_LIVES,
  MAX_AGE,
  PRESSURE_HALF_LIFE,
  REACTIONS,
  emotionMap,
  justiceSchema,
  openingSchema,
  stateSchema,
  type EmotionCause,
  type EmotionTrack,
  type VillageAppraisalBatch,
  type VillageEmotionError,
  type VillageEmotionState,
  type VillageJusticeControl,
} from "./emotion-profile.ts";
import { elapsedRecovery, recovered, recoveryPeriod } from "./emotion-recovery.ts";
import { impactsAt, type Impact } from "./emotion-signals.ts";
import type { VillageNeedsState } from "./needs-types.ts";

export type {
  EmotionCause,
  EmotionTrack,
  VillageAppraisalBatch,
  VillageEmotionError,
  VillageEmotionState,
  VillageJusticeControl,
} from "./emotion-profile.ts";

type EmotionResult<T> = Result<T, VillageEmotionError>;
type Curve = EmotionId | "pressure";

function initial(base: number, at: number): EmotionTrack {
  return { level: base, base, changedAt: at, age: 0, causes: [] };
}

/** Open at VID-02's current instant without writing to the body or its calendar. */
export function createVillageEmotions(
  body: VillageNeedsState,
  opening: unknown,
): EmotionResult<VillageEmotionState> {
  const parsed = openingSchema.safeParse(opening);
  if (!parsed.success) return err({ code: "INVALID_EMOTION_STATE" });
  const at = body.life.instant;
  const tracks = emotionMap((id) => initial(parsed.data.baselines[id] ?? 0, at));
  return ok({
    formatVersion: 1,
    resident: body.resident,
    at,
    lastBatchAt: null,
    tracks,
    pressure: initial(0, at),
  });
}

function periodOf(key: Curve): number {
  return key === "pressure" ? PRESSURE_HALF_LIFE : recoveryPeriod(key);
}

function validAge(track: EmotionTrack, key: Curve, at: number): boolean {
  if (track.changedAt > at) return false;
  const span = Math.min(MAX_AGE, at - track.changedAt);
  const cap = HALF_LIVES * periodOf(key);
  return track.age >= Math.min(cap, span) && track.age <= Math.min(cap, 4 * span);
}

function appliesTo(key: Curve, signal: keyof typeof REACTIONS): boolean {
  const [emotion, , pressure] = REACTIONS[signal];
  return key === "pressure" ? pressure !== 0 : emotion === key;
}

function validTrack(state: VillageEmotionState, key: Curve): boolean {
  const track = key === "pressure" ? state.pressure : state.tracks[key];
  if (!validAge(track, key, state.at)) return false;
  if (track.causes.length === 0) return track.level === track.base;
  if (state.lastBatchAt === null || track.changedAt > state.lastBatchAt) return false;
  let prior = 0;
  for (const cause of track.causes) {
    if (cause.alias <= prior) return false;
    if (!appliesTo(key, cause.signal)) return false;
    prior = cause.alias;
  }
  return true;
}

/** An appraisal can outlive its batch in several curves, always with the same attribution. */
function consistentCauses(state: VillageEmotionState): boolean {
  const seen = new Map<string, EmotionCause>();
  const tracks = [state.pressure, ...EMOTION_IDS.map((id) => state.tracks[id])];
  for (const track of tracks) {
    for (const cause of track.causes) {
      const receipt = `${track.changedAt}:${cause.alias}`;
      const prior = seen.get(receipt);
      if (prior && (prior.signal !== cause.signal || prior.person !== cause.person)) return false;
      seen.set(receipt, cause);
    }
  }
  return true;
}

function restored(saved: unknown): VillageEmotionState | null {
  const parsed = stateSchema.safeParse(saved);
  if (!parsed.success) return null;
  const state = parsed.data;
  if (state.lastBatchAt !== null && state.lastBatchAt > state.at) return null;
  if (state.pressure.base !== 0 || !validTrack(state, "pressure")) return null;
  if (!EMOTION_IDS.every((key) => validTrack(state, key))) return null;
  return consistentCauses(state) ? state : null;
}

interface Interval {
  readonly at: number;
  readonly elapsed: number;
  readonly impacts: readonly Impact[];
}

function relevant(key: Curve, impact: Impact): boolean {
  if (key === "pressure") return impact.pressure !== 0;
  return impact.emotion === key && (impact.delta !== 0 || impact.shift !== 0);
}

function update(track: EmotionTrack, key: Curve, interval: Interval): EmotionTrack {
  const period = periodOf(key);
  const age = Math.min(HALF_LIVES * period, track.age + interval.elapsed);
  const aged = { ...track, age };
  const changes = interval.impacts.filter((impact) => relevant(key, impact));
  if (changes.length === 0) return aged;
  const before = recovered(aged, period);
  let delta = 0;
  let shift = 0;
  for (const change of changes) {
    delta += key === "pressure" ? change.pressure : change.delta;
    if (key !== "pressure") shift += change.shift;
  }
  const level = clampInt(before + delta, 0, BP_SCALE);
  const base = clampInt(track.base + shift, 0, EMOTION_BASELINE_MAX);
  if (level === before && base === track.base) return aged;
  const causes = changes.map((change) => change.cause);
  return { level, base, age: 0, changedAt: interval.at, causes };
}

/** Apply one whole instant of private perceptions after recovering through the elapsed activities. */
export function advanceVillageEmotions(
  saved: unknown,
  body: VillageNeedsState,
  batch?: VillageAppraisalBatch,
): EmotionResult<VillageEmotionState> {
  const prior = restored(saved);
  if (prior === null) return err({ code: "INVALID_EMOTION_STATE" });
  const elapsed = elapsedRecovery(body, prior.at);
  if (prior.resident !== body.resident || elapsed === null)
    return err({ code: "INVALID_CALENDAR" });
  const at = body.life.instant;
  if (batch !== undefined && prior.lastBatchAt === at) return err({ code: "INVALID_APPRAISAL" });
  const impacts = batch === undefined ? [] : impactsAt(body, batch);
  if (impacts === null) return err({ code: "INVALID_APPRAISAL" });
  const interval = { at, elapsed, impacts };
  const tracks = emotionMap((id) => update(prior.tracks[id], id, interval));
  const pressure = update(prior.pressure, "pressure", interval);
  const lastBatchAt = batch === undefined ? prior.lastBatchAt : at;
  return ok({ ...prior, at, lastBatchAt, tracks, pressure });
}

/** Read the resident's current values. No read advances recovery or replaces a cause. */
export function readVillageEmotions(state: VillageEmotionState) {
  const emotions = emotionMap((key) => recovered(state.tracks[key], recoveryPeriod(key)));
  const pressure = recovered(state.pressure, PRESSURE_HALF_LIFE);
  return { emotions, pressure, overloaded: pressure >= URGENT };
}

const ADVERSE: readonly EmotionId[] = [
  "fear",
  "anger",
  "sadness",
  "disgust",
  "shame",
  "guilt",
  "jealousy",
];

/** An authorized observer sees a cue without any private state or receipt reference. */
export function observeVillageTension(state: VillageEmotionState): {
  readonly tension: "MARKED" | "TENSE" | "NONE";
} {
  const current = readVillageEmotions(state);
  if (current.overloaded) return { tension: "MARKED" };
  const tense = current.pressure >= 3000 || ADVERSE.some((id) => current.emotions[id] >= 5000);
  return { tension: tense ? "TENSE" : "NONE" };
}

/** Isolated daily control. Keep the legacy per-day integer rule and carry partial days. */
export function advanceVillageJusticeControl(
  saved: unknown,
  seconds: number,
): EmotionResult<VillageJusticeControl> {
  const parsed = justiceSchema.safeParse(saved);
  if (!parsed.success || !Number.isSafeInteger(seconds) || seconds < 0)
    return err({ code: "INVALID_JUSTICE_CONTROL" });
  const partial = parsed.data.remainderSeconds + (seconds % SECONDS_PER_DAY);
  const days = div(seconds, SECONDS_PER_DAY) + div(partial, SECONDS_PER_DAY);
  let deficit = parsed.data.deficit;
  for (let day = 0; day < days && deficit >= 10; day++) deficit -= div(deficit, 10);
  return ok({ formatVersion: 1, deficit, remainderSeconds: partial % SECONDS_PER_DAY });
}
