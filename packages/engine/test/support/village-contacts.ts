import { itemAt } from "../../src/domain/lookup.ts";
import { indexVillageEpisodes } from "../../src/village/episodes.ts";
import { emptyAgenda, scheduleEvent, cancelEvent } from "../../src/village/schedule.ts";
import type { Instant } from "../../src/village/calendar.ts";
import type { VillageFactId } from "../../src/village/ids.ts";
import { parseVillageVisits } from "../../src/village/visits-schema.ts";
import { value } from "./village.ts";
import { tenEchoArchive } from "./village-archive.ts";

import { population } from "./village-population.ts";

export const world = population();
export const source = {
  foundation: world.foundation,
  visits: world.visits,
  agenda: emptyAgenda(),
  episodes: value(indexVillageEpisodes(world.archive)),
};
export const plan = { formatVersion: 1, at: 100, kin: [], tasks: [] };
export const query = { resident: 0, key: { low: 2474, high: 74 }, cause: 0 };
export const family = itemAt(world.foundation.kinship, 0);
export const known = { resident: family.parent, contact: family.child, since: 0 };
export const task = { resident: 0, contact: 98, eventId: 501, revision: 1, since: 0 };

export function withNews(named: boolean, archive = tenEchoArchive().archive) {
  const impressions = [{ news: 1, resident: 2, importance: 10000, reportedBy: named ? 1 : null }];
  return {
    ...source,
    episodes: value(indexVillageEpisodes(archive, { formatVersion: 1, impressions })),
  };
}

export function atSquare(count: number, busy = false) {
  const period = { from: 1, until: 630720001, place: world.square };
  const stays = world.people
    .slice(0, count)
    .map(({ resident }) => ({ ...period, resident, eventId: 200 + resident, activity: "VISIT" }));
  const meetings = busy ? [{ ...period, attention: [0, 1], eventId: 400 }] : [];
  const visits = value(parseVillageVisits({ ...world.visits, stays, meetings }, world.foundation));
  return { ...source, visits };
}

export function scheduled(due = 100, cancelled = false) {
  const eventId = 501 as VillageFactId;
  const next = value(
    scheduleEvent(emptyAgenda(), { eventId, instant: due as Instant, phase: "ASSESS_OVERDUE" }),
  );
  const agenda = cancelled
    ? value(cancelEvent(next.agenda, { eventId, expectedRevision: 1 })).agenda
    : next.agenda;
  return { ...source, agenda };
}

export function simultaneous() {
  const result = value(
    scheduleEvent(scheduled().agenda, {
      eventId: 502 as VillageFactId,
      instant: 100 as Instant,
      phase: "SETTLE_TRANSFERS",
    }),
  );
  return { ...source, agenda: result.agenda };
}
