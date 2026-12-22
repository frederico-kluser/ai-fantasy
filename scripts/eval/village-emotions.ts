/** PSI-03 compares a household rest with a replay and the legacy justice control. */
import {
  advanceVillageEmotions,
  advanceVillageJusticeControl,
  advanceVillageNeeds,
  consolidateArchiveFact,
  createSlice,
  createVillageEmotions,
  createVillageNeeds,
  emptyVillageArchive,
  endSlice,
  hashState,
  indexVillageEpisodes,
  observeVillageTension,
  readVillageEmotions,
  recordArchiveNews,
  startVillageActivity,
  toBp,
  type CampaignState,
  type VillageNeedsState,
} from "@ai-fantasy/engine";

import { characterOf, must, presets, twoCharacterScene } from "./village-encounter-fixtures.ts";
import { openHousehold } from "./village-needs.ts";

const HOUR = 3600;

function opening() {
  const initial = openHousehold();
  const { resident, account, currency, food, water } = initial;
  const needs = must(
    createVillageNeeds(initial, {
      formatVersion: 1,
      resident,
      account,
      currency,
      food,
      water,
      levels: { ...initial.levels, thirst: 2500 },
      charges: [],
    }),
  );
  return must(
    startVillageActivity(needs, {
      activity: "REST",
      eventId: 30,
      place: 0,
      until: needs.life.instant + 3 * HOUR,
      lead: 0,
    }),
  );
}

function threat(body: VillageNeedsState) {
  const at = body.life.instant;
  const { resident } = body;
  const event = must(
    consolidateArchiveFact(emptyVillageArchive(), {
      kind: "OCCURRENCE",
      occurredAt: at,
      consolidatedAt: at,
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants: [resident],
      causes: [],
      fields: [
        {
          attribute: "COUNT",
          value: 1,
          subject: { kind: "SELF" },
          origin: "DIRECT_HISTORY",
          cause: null,
          readers: [{ kind: "RESIDENT", resident }],
          visibleAt: at,
        },
      ],
    }),
  );
  const seen = must(
    recordArchiveNews(event.archive, {
      source: { kind: "FACT", fact: event.fact.id, perspective: "DIRECT", perceivedAt: at },
      receipt: { resident, receivedAt: at },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    }),
  );
  const impression = { news: seen.news.id, resident, importance: 8000, reportedBy: null };
  const episodes = must(
    indexVillageEpisodes(seen.archive, { formatVersion: 1, impressions: [impression] }),
  );
  return {
    episodes,
    document: { formatVersion: 1, resident, at, appraisals: [{ alias: 1, signal: "THREAT" }] },
  };
}

function legacyOpening(): CampaignState {
  const state = twoCharacterScene(presets());
  const campaign = must(endSlice(state, { hours: 0, together: [] }));
  const first = campaign.characters[0];
  if (first === undefined) throw new Error("missing justice control subject");
  const justice = [{ target: characterOf(1), deficit: toBp(1000) }];
  const directed = { ...first.drives.directed, justice };
  const character = { ...first, drives: { ...first.drives, directed } };
  return { ...campaign, characters: [character, ...campaign.characters.slice(1)] };
}

function gap(campaign: CampaignState, hours: number) {
  const setup = { place: "social_interior", weather: "clear", startMinute: 480 };
  const slice = must(createSlice(presets(), campaign, setup, 23));
  return must(endSlice(slice.state, { hours, together: [] }));
}

function justiceControl() {
  const old = legacyOpening();
  const initial = { formatVersion: 1, deficit: 1000, remainderSeconds: 0 };
  const daily = must(advanceVillageJusticeControl(initial, 24 * HOUR));
  const half = must(advanceVillageJusticeControl(initial, 12 * HOUR));
  const split = must(advanceVillageJusticeControl(half, 12 * HOUR));
  return {
    village: { day: daily.deficit, halves: split.deficit },
    legacy: {
      day: gap(old, 24).characters[0]?.drives.directed.justice[0]?.deficit ?? null,
      halves: gap(gap(old, 12), 12).characters[0]?.drives.directed.justice[0]?.deficit ?? null,
    },
  };
}

/** Reopen at a non-hour cut and compare both complete states at the end of rest. */
export function observeVillageEmotions() {
  const body = opening();
  const begin = body.life.instant;
  const blank = must(createVillageEmotions(body, { formatVersion: 1, baselines: { fear: 1000 } }));
  const start = must(advanceVillageEmotions(blank, body, threat(body)));
  const last = must(advanceVillageNeeds(body, begin + 3 * HOUR));
  const now = must(advanceVillageEmotions(start, last));
  const middle = must(advanceVillageNeeds(body, begin + 3907));
  const partly = must(advanceVillageEmotions(start, middle));
  // VID-02 reconstructs the clock from its validated inputs. PSI-03
  // validates the private anchors saved at that same instant.
  const rebuilt = must(advanceVillageNeeds(opening(), middle.life.instant));
  const reload = must(advanceVillageEmotions(JSON.parse(JSON.stringify(partly)), rebuilt));
  const split = must(advanceVillageNeeds(rebuilt, begin + 3 * HOUR));
  const resumed = must(advanceVillageEmotions(reload, split));
  return {
    begin,
    end: last.life.instant,
    elapsed: last.life.instant - begin,
    initial: hashState([body, start]),
    savedCut: middle.life.instant,
    savedPrefix: hashState([middle, partly]),
    rebuiltPrefix: hashState([rebuilt, reload]),
    continuous: hashState([last, now]),
    reopened: hashState([split, resumed]),
    sameBody: hashState(last) === hashState(split),
    fearBefore: readVillageEmotions(start).emotions.fear,
    fearAfter: readVillageEmotions(now).emotions.fear,
    signalBefore: observeVillageTension(start),
    justice: justiceControl(),
  };
}

if (import.meta.main) console.log(JSON.stringify(observeVillageEmotions(), null, 2));
