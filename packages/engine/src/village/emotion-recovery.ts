/** Integer, activity-weighted recovery from the last effective stimulus (R07). */
import { itemAt } from "../domain/lookup.ts";
import { BP_SCALE, div } from "../domain/math.ts";
import type { EmotionId } from "../presets/emotions.ts";
import { HALF_LIVES, MAX_AGE, PERIOD_DIVISORS, type EmotionTrack } from "./emotion-profile.ts";
import type { NeedsHistoryEntry, VillageNeedsState } from "./needs-types.ts";

// Units of half a second of recovery per actual second, never a planned duration.
const RATE = {
  WAIT: 2,
  REST: 4,
  LEISURE: 3,
  WORK: 1,
  MEAL: 2,
  DRINK: 2,
  WASH: 2,
} as const satisfies Record<NeedsHistoryEntry["activity"], number>;

// Eighths of one half-life. The rational interpolation keeps the fractional
// part until the final division of the deviation from baseline.
const FACTORS = [10000, 9170, 8409, 7711, 7071, 6484, 5946, 5453, 5000] as const;
const HOUR = 3600;

/** Half-lives measured in half-seconds of effective recovery, profile 1. */
export function recoveryPeriod(id: EmotionId): number {
  if (id === "surprise") return 2 * 15 * 60;
  if (id === "boredom") return 2 * 2 * HOUR;
  return 2 * 6 * HOUR;
}

/** Interpolate deterministically, including negative deviations below baseline. */
export function recovered(track: EmotionTrack, period: number): number {
  const count = div(track.age, period);
  if (count >= HALF_LIVES) return track.base;
  const width = div(period, FACTORS.length - 1);
  const step = div(track.age % period, width);
  const tail = track.age % width;
  const numerator = itemAt(FACTORS, step) * (width - tail) + itemAt(FACTORS, step + 1) * tail;
  const denominator = BP_SCALE * width * itemAt(PERIOD_DIVISORS, count);
  return track.base + div((track.level - track.base) * numerator, denominator);
}

/** Sum actual contiguous intervals and the elapsed part of the open activity. */
export function elapsedRecovery(body: VillageNeedsState, from: number): number | null {
  const end = body.life.instant;
  if (end < from) return null;
  let cursor: number = end;
  let age = 0;
  // The open activity comes last. Walk backward only over the new suffix,
  // without copying the household's whole history for every small cut.
  for (let i = body.history.length; i >= 0 && cursor > from; i--) {
    const row = i === body.history.length ? body.active : itemAt(body.history, i);
    if (row === null) continue;
    if (Math.min(end, row.until) !== cursor || row.from > cursor) return null;
    const start = Math.max(row.from, from);
    const seconds = Math.min(MAX_AGE, cursor - start);
    age = Math.min(MAX_AGE, age + seconds * RATE[row.activity]);
    cursor = start;
  }
  return cursor === from ? age : null;
}
