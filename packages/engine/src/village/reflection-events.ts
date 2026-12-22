/** Private deliberation, ordered changes and completion of one personal minute. */
import { readVillageEmotions } from "./emotions.ts";
import type {
  Change,
  Clock,
  Episode,
  Track,
  VillageReflectionContext,
} from "./reflection-schema.ts";
import { evidence, HOUR, rated, threshold } from "./reflection-topic.ts";
import { MINUTE, nextAt, opportunity } from "./reflection-time.ts";

function replace(clock: Clock, next: Track): Clock {
  const tracks = clock.tracks.map((track) =>
    track.proposition === next.proposition ? next : track,
  );
  return { ...clock, tracks };
}

/** A missing vote suspends the issue until new personal contact, without erasing its receipt. */
function consult(track: Track, context: VillageReflectionContext) {
  const review = evidence(context, track.proposition);
  if (!review) return { track: { ...track, available: false, due: null, rate: 0 }, review };
  const repeats = track.basis === review.basis ? track.repeats : 0;
  return { track: { ...track, basis: review.basis, available: true, repeats }, review };
}

function applyChange(
  track: Track,
  change: Change,
  context: VillageReflectionContext,
  active: Episode | null,
): Track {
  if (change.kind === "RESOLVE") return { ...track, pending: false, sustained: false };
  const current = consult(track, context).track;
  if (!current.available) return current;
  const during = context.body.active?.activity ?? "IDLE";
  if (change.kind === "CHOOSE")
    return { ...current, due: { trigger: "CHOSEN", at: change.at, during } };
  if (current.remaining !== 0 || current.due || active?.proposition === track.proposition)
    return current;
  return { ...current, due: { trigger: "SPONTANEOUS", at: change.at, during } };
}

function changesAt(clock: Clock, context: VillageReflectionContext): Clock {
  let current = clock;
  let count = 0;
  for (const change of clock.changes) {
    if (change.at !== clock.at) break;
    const topic = current.tracks.find(({ proposition }) => proposition === change.proposition);
    if (topic) current = replace(current, applyChange(topic, change, context, current.active));
    count++;
  }
  return { ...current, changes: clock.changes.slice(count) };
}

function rank(a: Track, b: Track) {
  if (!a.due || !b.due) return 0;
  if (a.due.trigger !== b.due.trigger) return a.due.trigger === "CHOSEN" ? -1 : 1;
  return a.due.at - b.due.at || b.salience - a.salience || a.proposition - b.proposition;
}

function admit(clock: Clock, context: VillageReflectionContext): Clock {
  if (clock.active || opportunity(clock, context.body) !== clock.at) return clock;
  const due = clock.tracks.filter((track) => track.due !== null).sort(rank);
  let current = clock;
  for (const request of due) {
    const { track, review } = consult(request, context);
    current = replace(current, { ...track, due: null });
    if (!review || !request.due) continue;
    const { trigger, during, at: dueAt } = request.due;
    const { proposition, motive, receipt } = track;
    const { hypothesis, sourceCount } = review;
    const outcome = hypothesis === track.hypothesis ? "UNCHANGED" : "RECONSIDERED";
    const active: Episode = {
      basis: track.basis,
      proposition,
      motive,
      receipt,
      trigger,
      during,
      dueAt,
      from: clock.at,
      until: clock.at + MINUTE,
      sourceCount,
      hypothesis,
      outcome,
    };
    return { ...current, active };
  }
  return current;
}

function completed(clock: Clock): Clock | null {
  const episode = clock.active;
  if (!episode || episode.until !== clock.at) return clock;
  const draw = threshold(clock, episode.proposition);
  const topic = clock.tracks.find(({ proposition }) => proposition === episode.proposition);
  if (!topic || !draw) return null;
  const repeats = topic.basis === episode.basis ? topic.repeats + 1 : 0;
  const next = { ...topic, ...draw, repeats, hypothesis: episode.hypothesis };
  return { ...replace(clock, next), active: null, events: [...clock.events, episode] };
}

function pressureAt(clock: Clock, context: VillageReflectionContext) {
  const { body, emotions } = context;
  const boundary =
    clock.at % HOUR === 0 || body.active?.from === clock.at || emotions.lastBatchAt === clock.at;
  return boundary ? readVillageEmotions(emotions).pressure : clock.pressure;
}

/** Finish, apply the local decision log, admit at most one reflection, then schedule the next cut. */
export function settle(clock: Clock, context: VillageReflectionContext): Clock | null {
  const finished = completed(clock);
  if (!finished) return null;
  const admitted = admit(changesAt(finished, context), context);
  const pressure = pressureAt(admitted, context);
  const tracks = admitted.tracks.map((track) => rated(track, pressure));
  const current = { ...admitted, pressure, tracks };
  return { ...current, nextAt: nextAt(current, context.body) };
}
