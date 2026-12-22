/** Reconstruct private views and charge bounded reasoning without consuming a real draw. */
import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";

import {
  advanceLife,
  formVillageTraits,
  hashState,
  indexVillageClaims,
  indexVillageEpisodes,
  inferVillageBeliefs,
  recordFamilyEvents,
  type VillageInference,
  type VillageInferenceRequest,
} from "@ai-fantasy/engine";
import { z } from "zod";

import { instantOf, must } from "./village-encounter-fixtures.ts";
import { openFamilyScenario } from "./village-family.ts";
import {
  competing,
  disclose,
  reopen,
  secretPrefix,
  type Journal,
} from "./village-inference-records.ts";

const file = new URL("../../eval/village/inference/beliefs.json", import.meta.url);
const ability = z.int().min(0).max(10000);
const profile = z
  .strictObject({
    formatVersion: z.literal(1),
    proposition: z.int().positive(),
    perceptiveness: ability,
    intelligence: ability,
    selfConfidence: ability,
    limit: z.int().min(1).max(64),
    before: z.uint32(),
    after: z.uint32(),
  })
  .refine((input) => input.after === input.before + 1);
type Conditions = z.output<typeof profile>;
type Requests = VillageInferenceRequest["requests"];

function cut(
  data: Conditions,
  at: number,
  resident: number,
  requests: Requests,
): VillageInferenceRequest {
  const { formatVersion, proposition, perceptiveness, intelligence, selfConfidence, limit } = data;
  return {
    formatVersion,
    proposition,
    perceptiveness,
    intelligence,
    selfConfidence,
    limit,
    at,
    resident,
    requests,
  };
}

/** Rebuild one authenticated formation and personal claim reader for this cut. */
export function inferentialContext(
  journal: Journal,
  request: Pick<VillageInferenceRequest, "at" | "resident">,
) {
  const initial = openFamilyScenario();
  const life = must(advanceLife(initial.life, instantOf(request.at)));
  const family = must(recordFamilyEvents(life, initial.family, []));
  const { archive, claims: records, impressions: rows } = journal;
  const impressions = { formatVersion: 1, impressions: rows };
  const episodes = must(indexVillageEpisodes(archive, impressions));
  const claims = must(
    indexVillageClaims(archive, { formatVersion: 1, claims: records }, impressions),
  );
  const document = { formatVersion: 1, resident: request.resident, experiences: [] };
  const formation = must(formVillageTraits({ life, family, episodes }, document));
  return { claims, formation };
}

function read(journal: Journal, request: VillageInferenceRequest): VillageInference {
  return must(inferVillageBeliefs(inferentialContext(journal, request), request));
}

function compare(data: Conditions, version: number) {
  const { before, after, proposition } = data;
  const prefix = secretPrefix(before, proposition, version);
  const requests: Requests = [
    { kind: "ATTRIBUTE", id: 1, path: [2] },
    { kind: "ATTRIBUTE", id: 2, path: [2, 1] },
    { kind: "ATTRIBUTE", id: 3, path: [2, 0, 2] },
    { kind: "ASK", id: 4, path: [2] },
  ];
  const start = cut(data, before, 0, requests);
  const finish = cut(data, after, 0, requests);
  const restored = reopen(prefix);
  const ordered = disclose(prefix, proposition, after);
  const resumed = disclose(restored, proposition, after);
  const a = read(prefix, start);
  const b = read(ordered, finish);
  const sameStart = isDeepStrictEqual(a, read(restored, start));
  const sameEnd = isDeepStrictEqual(
    b,
    read(resumed, { ...finish, requests: requests.toReversed() }),
  );
  const futureInvisible = isDeepStrictEqual(a, read(ordered, start));
  return {
    prefix,
    a,
    b,
    futureInvisible,
    restored: sameStart && sameEnd && isDeepStrictEqual(ordered, resumed),
  };
}

function overview(data: Conditions) {
  const one = compare(data, 1);
  const two = compare(data, 2);
  const beforeSame = isDeepStrictEqual(one.a, two.a);
  const afterSame = isDeepStrictEqual(one.b, two.b);
  return {
    beforeSame,
    afterSame,
    firstDifference: beforeSame && !afterSame ? [data.before, data.after] : null,
    restored: one.restored && two.restored,
    futureInvisible: one.futureInvisible && two.futureInvisible,
    privateChange: !isDeepStrictEqual(one.prefix.archive.news, two.prefix.archive.news),
    sameFacts: isDeepStrictEqual(one.prefix.archive.facts, two.prefix.archive.facts),
    prefixes: [hashState(one.prefix), hashState(two.prefix)],
    initial: [hashState(one.a), hashState(two.a)],
    final: [hashState(one.b), hashState(two.b)],
    frequencies: [one.b.observed.frequencies, two.b.observed.frequencies],
  };
}

function cycle(data: Conditions, journal: Journal, resident: number, other: number) {
  const requests: Requests = [{ id: 1, kind: "ATTRIBUTE", path: [other, resident, other] }];
  const result = read(journal, cut(data, data.before, resident, requests));
  return { reason: result.queries[0]?.reason, used: result.cost.used };
}

function budgetCases(data: Conditions, journal: Journal) {
  const ask: Requests = [{ id: 1, kind: "ASK", path: [1] }];
  const incomplete = read(journal, { ...cut(data, data.before, 0, ask), limit: 4 });
  const requests: Requests = Array.from({ length: 64 }, (_, id) => ({
    id,
    kind: "ATTRIBUTE" as const,
    path: [1],
  }));
  const all = read(journal, cut(data, data.before, 0, requests));
  return {
    truncated: { reason: incomplete.queries[0]?.reason, ...incomplete.cost },
    ceiling: all.cost,
  };
}

/** R07 and R08 paired controls. Only authorized private reads reach inference. */
export function observeVillageInference() {
  const raw: unknown = JSON.parse(readFileSync(file, "utf8"));
  const data = profile.parse(raw);
  const lies = competing(data.before, data.proposition, "LIE");
  const errors = competing(data.before, data.proposition, "MISTAKE");
  const request = cut(data, data.before, 0, [{ id: 1, kind: "ATTRIBUTE", path: [1] }]);
  const guess = read(lies, request);
  const other = read(lies, cut(data, data.before, 1, [{ id: 1, kind: "ATTRIBUTE", path: [0] }]));
  const bluff = guess.queries[0]?.estimates[0]?.basis;
  return {
    formatVersion: data.formatVersion,
    ...overview(data),
    sameWithHiddenIntent: isDeepStrictEqual(guess, read(errors, request)),
    bluff,
    suspicions: [bluff, other.queries[0]?.estimates[0]?.basis],
    cycles: [cycle(data, lies, 0, 1), cycle(data, lies, 1, 0)],
    ...budgetCases(data, lies),
  };
}

if (import.meta.main) console.log(JSON.stringify(observeVillageInference(), null, 2));
