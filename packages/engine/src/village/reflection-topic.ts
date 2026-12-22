/** Personal evidence and the addressed threshold of one topic (PSI-08). */
import { div } from "../domain/math.ts";
import { err, ok } from "../domain/result.ts";
import { hashState } from "../session/hash.ts";
import { drawAddress, drawVillage } from "./draws.ts";
import { readVillageEmotions } from "./emotions.ts";
import type {
  Change,
  Clock,
  Opening,
  ReflectionResult,
  Track,
  VillageReflectionContext,
} from "./reflection-schema.ts";

export const HOUR = 3600;

/** Fingerprint the origins perceived in each version, ignoring repetition and fading strength. */
export function evidence(
  context: VillageReflectionContext,
  proposition: number,
  at: number = context.body.life.instant,
) {
  const { resident } = context.body;
  const read = context.claims.read({ resident, proposition, at });
  if (
    !read.ok ||
    read.value.resident !== resident ||
    read.value.proposition !== proposition ||
    read.value.cut !== at
  )
    return null;
  const sources = read.value.alternatives.flatMap(({ version, evidence }) =>
    evidence.map(
      ({ channel, origin }) => [version, channel === "REPORT" ? 1 : 0, origin ?? -1] as const,
    ),
  );
  sources.sort((a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2]);
  if (sources.length === 0) return null;
  return {
    basis: hashState(sources),
    hypothesis: read.value.acceptedVersion,
    sourceCount: sources.length,
  };
}

/** Issue the next receipt once per episode, independent of iteration order or cuts. */
export function threshold(clock: Pick<Clock, "key" | "resident" | "at">, proposition: number) {
  const address = drawAddress({
    domain: "PRIVATE_SEARCH",
    purpose: 80,
    entity: clock.resident,
    instant: clock.at,
    cause: proposition,
    position: 0,
  });
  const draw = drawVillage(clock.key, address, { kind: "UNIFORM", bound: 9000 });
  if (!draw.ok) return null;
  return { receipt: draw.value.receipt, remaining: (1000 + draw.value.outcome) * HOUR };
}

/** Rate in basis points per hour of exposure, with one division per repetition weight. */
export function rated(track: Track, pressure: number): Track {
  const base = track.salience + (track.pending ? 2500 : 0) + div(pressure, 2);
  const rate = track.sustained ? base : div(base, 1 + track.repeats);
  return { ...track, rate: track.available ? rate : 0 };
}

const priority = { REFRESH: 0, RESOLVE: 1, CHOOSE: 2 };
export function changeOrder(a: Change, b: Change) {
  return a.at - b.at || priority[a.kind] - priority[b.kind] || a.proposition - b.proposition;
}

function initialTopic(
  opening: Opening,
  context: VillageReflectionContext,
  topic: Opening["topics"][number],
): ReflectionResult<Track> {
  const { resident, life } = context.body;
  const personal = evidence(context, topic.proposition);
  if (!personal) return err({ code: "NO_PRIVATE_EVIDENCE" });
  const draw = threshold({ key: opening.key, resident, at: life.instant }, topic.proposition);
  if (!draw) return err({ code: "INVALID_DRAW" });
  const sustained = opening.style === "RUMINATIVE" && topic.pending;
  return ok({
    ...topic,
    ...draw,
    basis: personal.basis,
    hypothesis: personal.hypothesis,
    available: true,
    sustained,
    repeats: 0,
    rate: 0,
    due: null,
  });
}

/** Validate and canonically order all topics and the known personal decision log. */
export function openTopics(
  opening: Opening,
  context: VillageReflectionContext,
): ReflectionResult<Clock> {
  const { topics, changes, ...profile } = opening;
  const { resident, life } = context.body;
  const at = life.instant;
  const ids = new Set(topics.map((topic) => topic.proposition));
  if (ids.size !== topics.length || changes.some((row) => row.at < at || !ids.has(row.proposition)))
    return err({ code: "INVALID_REFLECTION" });
  const pressure = readVillageEmotions(context.emotions).pressure;
  const tracks: Track[] = [];
  for (const topic of [...topics].sort((a, b) => a.proposition - b.proposition)) {
    const track = initialTopic(opening, context, topic);
    if (!track.ok) return track;
    tracks.push(rated(track.value, pressure));
  }
  return ok({
    ...profile,
    openedAt: at,
    resident,
    at,
    tracks,
    pressure,
    changes: [...changes].sort(changeOrder),
    active: null,
    events: [],
    spent: 0,
    nextAt: null,
  });
}
