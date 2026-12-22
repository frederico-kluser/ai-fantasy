/** Structural decoding is followed by a check against the calendar and addressed draws. */
import { hashState } from "../session/hash.ts";
import type { Clock, Episode, Track, VillageReflectionContext } from "./reflection-schema.ts";
import { MINUTE, quota, windowAt } from "./reflection-time.ts";
import { changeOrder, evidence, rated, threshold } from "./reflection-topic.ts";

function activeFits(clock: Clock, context: VillageReflectionContext) {
  const episode = clock.active;
  if (!episode) return true;
  const { body } = context;
  if (!body.active || body.active.from > episode.from) return false;
  return windowAt(body, episode.until) === clock.at;
}

function matchesAccount(episode: Episode, context: VillageReflectionContext) {
  const own = evidence(context, episode.proposition, episode.from);
  return (
    own !== null &&
    own.basis === episode.basis &&
    own.hypothesis === episode.hypothesis &&
    own.sourceCount === episode.sourceCount
  );
}

function validEvent(clock: Clock, episode: Episode, index: number) {
  if (episode.dueAt < clock.openedAt || episode.dueAt > episode.from) return false;
  if (episode.until - episode.from !== MINUTE) return false;
  if (quota(episode.from, clock.events[index - 1], clock.events[index - 2]) !== episode.from)
    return false;
  if (episode === clock.active) return episode.from <= clock.at && episode.until > clock.at;
  return episode.until <= clock.at;
}

function replay(clock: Clock, track: Track, at: number) {
  const expected = threshold({ ...clock, at }, track.proposition);
  if (!expected || hashState(expected.receipt) !== hashState(track.receipt)) return false;
  if (track.remaining > expected.remaining || track.rate !== rated(track, clock.pressure).rate)
    return false;
  if (track.sustained && (!track.pending || clock.style !== "RUMINATIVE")) return false;
  if (track.due) return track.due.at <= clock.at && track.available;
  return true;
}

function matchesDraw(clock: Clock, episode: Episode, at: number) {
  const expected = threshold({ ...clock, at }, episode.proposition);
  return expected !== null && hashState(expected.receipt) === hashState(episode.receipt);
}

function history(
  clock: Clock,
  topics: ReadonlyMap<number, Track>,
  context: VillageReflectionContext,
) {
  const last = new Map<number, number>();
  const episodes = clock.active ? [...clock.events, clock.active] : clock.events;
  for (const [index, episode] of episodes.entries()) {
    if (!validEvent(clock, episode, index) || !matchesAccount(episode, context)) return false;
    const id = episode.proposition;
    if (topics.get(id)?.motive !== episode.motive) return false;
    const at = last.get(id) ?? clock.openedAt;
    if (!matchesDraw(clock, episode, at)) return false;
    if (episode !== clock.active) last.set(id, episode.until);
  }
  return clock.tracks.every((track) =>
    replay(clock, track, last.get(track.proposition) ?? clock.openedAt),
  );
}

function canonical(clock: Clock, topics: ReadonlyMap<number, Track>) {
  let prior = 0;
  for (const track of clock.tracks) {
    if (track.proposition <= prior) return false;
    prior = track.proposition;
  }
  for (const [index, change] of clock.changes.entries()) {
    const previous = clock.changes[index - 1];
    if (change.at <= clock.at || !topics.has(change.proposition)) return false;
    if (previous && changeOrder(previous, change) > 0) return false;
  }
  return true;
}

/** Reject impossible time budgets and event sequences even when a digest was recalculated. */
export function consistent(clock: Clock, context: VillageReflectionContext) {
  if (clock.openedAt > clock.at || (clock.nextAt !== null && clock.nextAt <= clock.at))
    return false;
  const partial = clock.active ? clock.at - clock.active.from : 0;
  if (clock.spent !== clock.events.length * MINUTE + partial) return false;
  const topics = new Map(clock.tracks.map((track) => [track.proposition, track]));
  return canonical(clock, topics) && history(clock, topics, context) && activeFits(clock, context);
}
