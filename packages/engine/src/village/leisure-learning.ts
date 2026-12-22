/** Learning is a fold over confirmed stays. A proposal never contributes practice. */
import { BP_SCALE, div } from "../domain/math.ts";
import { err, ok } from "../domain/result.ts";
import { canonicalize } from "../session/canonical.ts";
import { hashState } from "../session/hash.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import type { ResidentId } from "./ids.ts";
import {
  historySchema,
  reportSchema,
  type LeisureExperience,
  type LeisureLearning,
  type LeisureOption,
  type LeisureResult,
  type Offer,
  type VillageLeisure,
  type VillageLeisureContext,
} from "./leisure-schema.ts";
import { leisureCovers } from "./routine-day.ts";
import type { VillageVisits } from "./visits-types.ts";

type Activity = Pick<Offer, "place" | "pursuit">;
interface Track {
  readonly interest: number;
  readonly practice: number;
  readonly pleasure: number;
  readonly variation: number;
  readonly end: number;
}
export type Tastes = ReadonlyMap<string, Track>;
const fresh: Track = { interest: 0, practice: 0, pleasure: 0, variation: -1, end: 0 };
const MIN_RETAINED_PLEASURE = 1000;

function subject({ pursuit }: Activity): string {
  if (pursuit.kind === "WALK") return pursuit.kind;
  const id = pursuit.kind === "VISIT" ? pursuit.resident : pursuit.topic;
  return pursuit.kind + "/" + String(id);
}

function variation({ pursuit, place }: Activity) {
  return pursuit.kind === "HOBBY" ? pursuit.variation : place;
}

function enjoyment(prior: Track, activity: Activity, from: number) {
  const familiar = prior.variation === variation(activity);
  if (familiar && from - prior.end < SECONDS_PER_DAY) return div(prior.pleasure, 2);
  return 5000 + div(prior.interest, 2);
}

function skill(practice: number) {
  return Math.min(BP_SCALE, div(practice, 60));
}

/** The same novelty and skill state is used for selection and feedback. */
export function taste(tastes: Tastes, activity: Activity, from: number) {
  const track = tastes.get(subject(activity)) ?? fresh;
  return {
    interest: track.interest,
    pleasure: enjoyment(track, activity, from),
    skill: skill(track.practice),
  };
}

function learn(tracks: Map<string, Track>, row: LeisureExperience) {
  const key = subject(row);
  const prior = tracks.get(key) ?? fresh;
  const pleasure = enjoyment(prior, row, row.from);
  const distance = pleasure - prior.interest;
  const interest =
    pleasure < MIN_RETAINED_PLEASURE
      ? 0
      : prior.interest + (div(distance, 4) || Math.sign(distance));
  const practice = prior.practice + row.practiceSeconds;
  tracks.set(key, { interest, pleasure, practice, variation: variation(row), end: row.until });
  return {
    eventId: row.eventId,
    interestBefore: prior.interest,
    interestAfter: interest,
    skillBefore: skill(prior.practice),
    skillAfter: skill(practice),
  };
}

function matchesAttendance(
  visits: VillageVisits,
  row: LeisureExperience,
  guest: ResidentId,
  attention: readonly ResidentId[],
) {
  return (
    attention.length === 2 &&
    attention.includes(row.resident) &&
    attention.includes(guest) &&
    leisureCovers(visits, guest, row)
  );
}

function matchesMeeting(visits: VillageVisits, row: LeisureExperience): boolean {
  const { pursuit } = row;
  if (pursuit.kind !== "VISIT") return true;
  if (!pursuit.accepted || pursuit.resident === row.resident) return false;
  const meeting = visits.meetings.find((item) => item.eventId === pursuit.meeting);
  if (
    !meeting ||
    meeting.place !== row.place ||
    meeting.from !== row.from ||
    meeting.until !== row.until
  )
    return false;
  return matchesAttendance(visits, row, pursuit.resident, meeting.attention);
}

function supported(visits: VillageVisits, row: LeisureExperience): boolean {
  if (row.practiceSeconds > row.until - row.from) return false;
  if (row.practiceSeconds > 0 && row.pursuit.kind !== "HOBBY") return false;
  const stay = visits.stays.find((item) => item.eventId === row.eventId);
  if (stay?.activity !== "LEISURE" || stay.resident !== row.resident || stay.place !== row.place)
    return false;
  return stay.from === row.from && stay.until === row.until && matchesMeeting(visits, row);
}

function verifiedHistory(ctx: VillageLeisureContext) {
  const parsed = historySchema.safeParse(ctx.history === undefined ? [] : ctx.history);
  if (!parsed.success) return null;
  const history = parsed.data.sort((a, b) => a.from - b.from || a.eventId - b.eventId);
  const historyHash = hashState(history);
  const expected = ctx.historyHash;
  if ((history.length > 0 || expected !== undefined) && expected !== historyHash) return null;
  return { history, historyHash };
}

/** Every confirmation belongs to an earlier, distinct, completed stay of the same person. */
export function restore(ctx: VillageLeisureContext, from: number) {
  const verified = verifiedHistory(ctx);
  if (!verified) return null;
  const tastes = new Map<string, Track>();
  let end = 0;
  for (const row of verified.history) {
    if (row.resident !== ctx.values.resident || row.from < end || row.until > from) return null;
    if (!supported(ctx.visits, row)) return null;
    learn(tastes, row);
    end = row.until;
  }
  return { tastes, ...verified };
}

function matchesSelection(result: VillageLeisure, selected: LeisureOption): boolean {
  const eventId = result.day.journal[0]?.chosen.eventId;
  const original = result.options.find((row) => row.eventId === eventId);
  return (
    original !== undefined &&
    canonicalize(original) === canonicalize(selected) &&
    hashState(result.history) === result.historyHash
  );
}

/** Confirm the chosen stay at its end with actual practice time measured by the coordinator.
 * Replay on the same decision returns the same history. An invalid report publishes no gain.
 */
export function recordVillageLeisure(
  result: VillageLeisure,
  raw: unknown,
): LeisureResult<LeisureLearning> {
  const parsed = reportSchema.safeParse(raw);
  const { day, chosen, from, until, history } = result;
  if (!parsed.success || !chosen || !matchesSelection(result, chosen))
    return err({ code: "INVALID_REPORT" });
  const { resident, eventId, at, practiceSeconds } = parsed.data;
  if (resident !== day.resident || at !== until || eventId !== chosen.eventId)
    return err({ code: "INVALID_REPORT" });
  const row = {
    resident,
    eventId,
    from,
    until,
    place: chosen.place,
    pursuit: chosen.pursuit,
    practiceSeconds,
  };
  if (!supported(day.visits, row)) return err({ code: "INVALID_REPORT" });
  const tastes = new Map<string, Track>();
  for (const prior of history) learn(tastes, prior);
  const change = learn(tastes, row);
  const updated = [...history, row];
  return ok({ history: updated, historyHash: hashState(updated), change });
}
