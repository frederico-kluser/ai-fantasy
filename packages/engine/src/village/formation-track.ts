/** Civil-day formation windows. Only a closed window can move a fixed trait. */
import { toBipolarBp } from "../domain/bp.ts";
import {
  CRYSTAL_ACTS,
  CRYSTAL_SLICES,
  CRYSTAL_STEP,
  CRYSTAL_THRESHOLD,
  TENDENCY_WEIGHT,
} from "../domain/constants.ts";
import { approach, div, mulBp } from "../domain/math.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import type {
  FormationWindow,
  Practice,
  TraitChange,
  VillageTraitTrack,
} from "./formation-profile.ts";

/** Local replay cursor, never shared across residents, traits or calls. */
interface Cursor {
  day: number;
  fixed: number;
  tendency: number;
  pending: FormationWindow | null;
  readonly changes: TraitChange[];
}

function qualify(cursor: Cursor, sample: Practice, index: number): FormationWindow | null {
  const { tendency, pending } = cursor;
  if (Math.abs(tendency) < CRYSTAL_THRESHOLD || Math.sign(tendency) !== Math.sign(sample.signal))
    return null;
  const through = sample.at;
  if (pending === null)
    return { first: index, last: index, count: 1, days: 1, from: through, through };
  const extra = div(pending.through, SECONDS_PER_DAY) === cursor.day ? 0 : 1;
  return { ...pending, last: index, count: pending.count + 1, days: pending.days + extra, through };
}

function closeDay(cursor: Cursor): void {
  const { pending: window, tendency, fixed: before } = cursor;
  if (window === null || window.count < CRYSTAL_ACTS || window.days < CRYSTAL_SLICES) return;
  if (window.through - window.from < SECONDS_PER_DAY) return;
  const at = ((cursor.day + 1) * SECONDS_PER_DAY) as Instant;
  const after = toBipolarBp(before + Math.sign(tendency) * CRYSTAL_STEP);
  if (before !== after) cursor.changes.push({ at, before, after, tendency, window });
  cursor.fixed = after;
  cursor.pending = null;
}

// The last few points would survive truncation forever. Finish them one per day.
function advanceDays(cursor: Cursor, at: Instant): void {
  const target = div(at, SECONDS_PER_DAY);
  while (cursor.day < target && cursor.tendency !== 0) {
    closeDay(cursor);
    const amount = Math.max(1, div(Math.abs(cursor.tendency), 10));
    cursor.tendency -= Math.sign(cursor.tendency) * amount;
    if (Math.abs(cursor.tendency) < CRYSTAL_THRESHOLD) cursor.pending = null;
    cursor.day++;
  }
  cursor.day = target;
}

/** Replay one chronological axis, preserving the classified samples supporting every step. */
export function replayTrait(practices: readonly Practice[], at: Instant): VillageTraitTrack {
  const cursor: Cursor = { day: 0, fixed: 0, tendency: 0, pending: null, changes: [] };
  const samples = [];
  for (const sample of practices) {
    advanceDays(cursor, sample.at);
    cursor.tendency = approach(cursor.tendency, sample.signal, sample.rate);
    cursor.pending = qualify(cursor, sample, samples.length);
    samples.push({ ...sample, tendency: cursor.tendency });
  }
  advanceDays(cursor, at);
  const { fixed, tendency, pending, changes } = cursor;
  const effective = toBipolarBp(fixed + mulBp(tendency, TENDENCY_WEIGHT));
  return { samples, changes, pending, fixed, tendency, effective };
}
