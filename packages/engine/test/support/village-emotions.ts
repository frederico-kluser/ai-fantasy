/** Synthetic perception chains and actual VID-02 intervals for PSI-03. */
import { emptyVillageArchive } from "../../src/village/archive.ts";
import { indexVillageEpisodes } from "../../src/village/episodes.ts";
import { startVillageActivity } from "../../src/village/needs.ts";
import {
  factInput,
  factNewsSource,
  field,
  newsInput,
  newsSource,
  recordFactOk,
  recordNewsOk,
  residentReader,
} from "./village-archive.ts";
import { START, needsState } from "./village-needs.ts";
import { value } from "./village.ts";

export const HOUR = 3600;
export const OPENING = { formatVersion: 1, baselines: { fear: 1000 } };

export function awake(hours = 12) {
  const body = needsState({ thirst: 0 });
  return value(startVillageActivity(body, { activity: "WAIT", until: START + hours * HOUR }));
}

interface Message {
  readonly at: number;
  readonly importance: number;
  readonly speaker?: number;
  readonly hidden?: boolean;
  readonly recipient?: number;
}

function incident() {
  const readers = [0, 1, 2].map(residentReader);
  return recordFactOk(
    emptyVillageArchive(),
    factInput({
      occurredAt: START,
      fields: [field({ attribute: "COUNT", value: 1, readers, visibleAt: START })],
    }),
  );
}

/** A named teller must actually have seen the event before passing it on. */
export function inbox(messages: readonly Message[]) {
  const fact = incident();
  let archive = fact.archive;
  const impressions = [];
  for (const message of messages) {
    const { at, importance, speaker } = message;
    const resident = message.recipient ?? 0;
    let source = factNewsSource(fact.fact.id, "DIRECT", at);
    if (speaker !== undefined) {
      const first = recordNewsOk(
        archive,
        newsInput({ source, recipient: speaker, receivedAt: at }),
      );
      archive = first.archive;
      source = newsSource(first.news.id);
    }
    const copy = recordNewsOk(archive, newsInput({ source, recipient: resident, receivedAt: at }));
    archive = copy.archive;
    const reportedBy = message.hidden ? null : (speaker ?? null);
    impressions.push({ news: copy.news.id, importance, resident, reportedBy });
  }
  return value(indexVillageEpisodes(archive, { formatVersion: 1, impressions }));
}

export function perception(
  at: number,
  appraisals: readonly unknown[],
  messages: readonly Message[],
) {
  return {
    document: { formatVersion: 1, resident: 0, at, appraisals },
    episodes: inbox(messages),
  };
}

export function shock(signal: string, importance = 8000) {
  return perception(START, [{ alias: 1, signal }], [{ at: START, importance }]);
}
