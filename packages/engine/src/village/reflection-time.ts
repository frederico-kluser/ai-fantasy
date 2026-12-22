/** Personal calendar reservations and exact integrated exposure for PSI-08. */
import { div } from "../domain/math.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import { nextNeedsWake, type VillageNeedsState } from "./needs.ts";
import type { Clock, Track, Episode } from "./reflection-schema.ts";
import { HOUR } from "./reflection-topic.ts";
import { TRANSACTION_INT_MAX } from "./transaction-types.ts";

export const MINUTE = 60;
const PAUSE = 600;

/** The beginning of a new civil day releases the cap but never the inter-episode pause. */
export function quota(at: number, last: Episode | undefined, prior: Episode | undefined) {
  const today = at - (at % SECONDS_PER_DAY);
  const midnight = today + SECONDS_PER_DAY;
  const gap = last ? Math.max(at, last.until + PAUSE) : at;
  if (prior && prior.from >= today) return Math.max(gap, midnight);
  return gap + MINUTE > midnight ? Math.max(gap, midnight) : gap;
}

function occupiedUntil(body: VillageNeedsState, until: number) {
  const { visits, resident, life } = body;
  let free: number = life.instant;
  for (const stay of visits.stays) {
    if (stay.resident === resident && stay.from < until) free = Math.max(free, stay.until);
  }
  for (const move of visits.moves) {
    if (move.resident === resident && move.departAt < until) free = Math.max(free, move.arriveAt);
  }
  return free;
}

/** Require an entire uninterrupted free interval. A planned meeting already has a stay. */
export function windowAt(body: VillageNeedsState, until: number): number | null {
  const wake = nextNeedsWake(body);
  if (!wake) return null;
  if (body.active?.activity !== "WAIT" || wake.at < until) return wake.at;
  return occupiedUntil(body, until);
}

/** Return the nearest instant worth checking for a pending impulse, even at the daily cap. */
export function opportunity(clock: Clock, body: VillageNeedsState): number | null {
  if (!clock.tracks.some(({ due }) => due !== null)) return null;
  const eligible = quota(clock.at, clock.events.at(-1), clock.events.at(-2));
  if (eligible > clock.at) return eligible;
  if (clock.at + MINUTE > TRANSACTION_INT_MAX) return null;
  return windowAt(body, clock.at + MINUTE);
}

function paused(clock: Clock, body: VillageNeedsState) {
  return clock.active !== null || body.active === null || body.active.activity === "REST";
}

/** Carry unused exposure across arbitrary non-causal cuts. No repeat draw for a pending cause. */
function accrue(track: Track, clock: Clock, body: VillageNeedsState, at: number): Track {
  if (body.active?.activity === "REST") return { ...track, sustained: false };
  if (paused(clock, body) || track.due || track.rate === 0) return track;
  const remaining = Math.max(0, track.remaining - (at - clock.at) * track.rate);
  if (remaining > 0) return { ...track, remaining };
  const during = body.active?.activity ?? "IDLE";
  return { ...track, remaining, due: { trigger: "SPONTANEOUS", at, during } };
}

/** Charge exactly the elapsed portion of a reserved minute. */
export function elapsed(clock: Clock, body: VillageNeedsState, at: number): Clock {
  const spent = clock.spent + (clock.active ? at - clock.at : 0);
  const tracks = clock.tracks.map((track) => accrue(track, clock, body, at));
  return { ...clock, tracks, at, spent };
}

function crossing(clock: Clock, body: VillageNeedsState) {
  if (paused(clock, body)) return null;
  let earliest = TRANSACTION_INT_MAX + 1;
  for (const { rate, remaining, due } of clock.tracks) {
    if (!due && rate > 0) earliest = Math.min(earliest, clock.at + div(remaining + rate - 1, rate));
  }
  return earliest;
}

/** Every new private wake is strictly in the future, or absent when no clock can run. */
export function nextAt(clock: Clock, body: VillageNeedsState): number | null {
  const hour = clock.pressure > 0 ? clock.at + HOUR - (clock.at % HOUR) : null;
  const admission = clock.active?.until ?? opportunity(clock, body);
  const candidates = [clock.changes[0]?.at, hour, admission, crossing(clock, body)];
  let next = TRANSACTION_INT_MAX + 1;
  for (const at of candidates) {
    if (at !== null && at !== undefined && at > clock.at) next = Math.min(next, at);
  }
  return next > TRANSACTION_INT_MAX ? null : next;
}
