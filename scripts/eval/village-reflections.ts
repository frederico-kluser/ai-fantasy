/** PSI-08 compares one chosen recollection, a spontaneous one and a replay across civil days. */
import {
  SECONDS_PER_DAY,
  advanceVillageReflections,
  consolidateArchiveFact,
  createVillageEmotions,
  createVillageNeeds,
  createVillageReflections,
  emptyVillageArchive,
  hashState,
  indexVillageClaims,
  recordArchiveNews,
  startVillageActivity,
  type VillageReflectionContext,
  type VillageReflectionState,
} from "@ai-fantasy/engine";

import { instantOf, must, residentOf } from "./village-encounter-fixtures.ts";
import { openHousehold } from "./village-needs.ts";

const END = 5 * SECONDS_PER_DAY - 1;
const TOPIC = { proposition: 7, motive: "RUMOR", salience: 10_000, pending: true };
const PROFILE = {
  formatVersion: 1,
  key: { low: 17, high: 23 },
  style: "RUMINATIVE",
  topics: [TOPIC],
  changes: [],
};

function payment(at: number) {
  const witness = residentOf(1);
  const readers = [0, 1].map((id) => ({ kind: "RESIDENT" as const, resident: residentOf(id) }));
  const time = instantOf(at);
  const fact = must(
    consolidateArchiveFact(emptyVillageArchive(), {
      kind: "PAYMENT",
      occurredAt: time,
      consolidatedAt: time,
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants: [witness],
      causes: [],
      fields: [
        {
          attribute: "AMOUNT",
          value: 7,
          subject: { kind: "SELF" },
          origin: "DIRECT_HISTORY",
          cause: null,
          readers,
          visibleAt: time,
        },
      ],
    }),
  );
  return must(
    recordArchiveNews(fact.archive, {
      source: { kind: "FACT", fact: fact.fact.id, perspective: "DIRECT", perceivedAt: time },
      receipt: { resident: witness, receivedAt: time },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    }),
  );
}

/** The resident's copy of a payment report used by PSI-08 and MEN-02. */
export function report(at: number) {
  const witness = payment(at);
  const added = must(
    recordArchiveNews(witness.archive, {
      source: { kind: "NEWS", news: witness.news.id },
      receipt: { resident: residentOf(0), receivedAt: instantOf(at) },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    }),
  );
  const news = added.news.id;
  const claim = {
    news,
    resident: 0,
    proposition: 7,
    action: "REPORT",
    target: null,
    cue: "SPEAKER",
    trust: 0,
    diagnosis: "RUMOR",
  };
  const impression = { news, resident: 0, reportedBy: 1, importance: 10_000 };
  const claims = must(
    indexVillageClaims(
      added.archive,
      { formatVersion: 1, claims: [claim] },
      { formatVersion: 1, impressions: [impression] },
    ),
  );
  return { archive: added.archive, claims };
}

function opening() {
  const initial = openHousehold();
  const { resident, account, currency, food, water } = initial;
  // Begin beyond all crossings to keep the isolated WAIT open across all five days.
  const idle = must(
    createVillageNeeds(initial, {
      formatVersion: 1,
      resident,
      account,
      currency,
      food,
      water,
      levels: { fatigue: 9000, hunger: 9000, thirst: 9000, hygiene: 9000 },
      charges: [],
    }),
  );
  const body = must(startVillageActivity(idle, { activity: "WAIT", until: END }));
  const emotions = must(createVillageEmotions(body, { formatVersion: 1, baselines: {} }));
  const { archive, claims } = report(body.life.instant);
  return { archive, context: { body, emotions, claims } };
}

function replay(initial: VillageReflectionState, context: VillageReflectionContext, first: number) {
  const day = SECONDS_PER_DAY;
  const begin = initial.at;
  const cuts = [
    begin + 7,
    first + 37,
    begin + day / 2,
    begin + day,
    2 * day,
    3 * day,
    4 * day,
    END,
  ];
  let current = { state: initial, body: context.body, emotions: context.emotions };
  let divergence: number | null = null;
  for (const cut of cuts) {
    const restored = JSON.parse(JSON.stringify(current.state)) as unknown;
    current = must(
      advanceVillageReflections(restored, { ...current, claims: context.claims }, cut),
    );
    const direct = must(advanceVillageReflections(initial, context, cut));
    if (divergence === null && hashState(direct) !== hashState(current)) divergence = cut;
  }
  return { cuts, divergence, restored: hashState(current) };
}

function firstMinute(state: VillageReflectionState) {
  const episode = state.events[0];
  if (!episode) throw new Error("Expected a private return");
  return episode.from;
}

function deliberate(context: VillageReflectionContext) {
  const at = context.body.life.instant;
  const changes = [{ kind: "CHOOSE", proposition: 7, at }];
  const initial = must(createVillageReflections(context, { ...PROFILE, changes }));
  return firstMinute(must(advanceVillageReflections(initial, context, at + 60)).state);
}

function timeline(state: VillageReflectionState) {
  const { events } = state;
  return {
    returns: events.length,
    sources: Math.max(...events.map((item) => item.sourceCount)),
    starts: events.map((item) => item.from),
    unchanged: events.filter((item) => item.outcome === "UNCHANGED").length,
    deferred: events.reduce((sum, item) => sum + item.from - item.dueAt, 0),
    spent: state.spent,
    nextAt: state.nextAt,
  };
}

/** Compare every sampled resumed prefix against a single jump from the same private evidence. */
export function observeVillageReflections() {
  const { archive, context } = opening();
  const question = { resident: 0, proposition: 7, at: END };
  const before = hashState(archive);
  const vote = hashState(must(context.claims.read(question)));
  const initial = must(createVillageReflections(context, PROFILE));
  const direct = must(advanceVillageReflections(initial, context, END));
  const spontaneous = firstMinute(direct.state);
  return {
    begin: initial.at,
    end: direct.state.at,
    initial: hashState({ state: initial, body: context.body, emotions: context.emotions }),
    final: hashState(direct),
    ...replay(initial, context, spontaneous),
    chosen: deliberate(context),
    spontaneous,
    ...timeline(direct.state),
    archiveUnchanged: hashState(archive) === before,
    privateVoteUnchanged: hashState(must(context.claims.read(question))) === vote,
  };
}

function measure() {
  const result = observeVillageReflections();
  const elapsed = Array.from({ length: 20 }, () => {
    const begin = performance.now();
    if (hashState(observeVillageReflections()) !== hashState(result))
      throw new Error("Nondeterministic PSI-08 observation");
    return performance.now() - begin;
  }).sort((a, b) => a - b);
  const meanMs = elapsed.reduce((sum, current) => sum + current, 0) / elapsed.length;
  return { ...result, runs: elapsed.length, meanMs, p95Ms: elapsed.at(18) };
}

if (import.meta.main) console.log(JSON.stringify(measure(), null, 2));
