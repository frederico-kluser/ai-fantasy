/** A reproducible manual, two siblings and authenticated opportunities in the village square. */
import type { VillageSkillReplay } from "../../src/village/skills.ts";
import { emptyVillageArchive } from "../../src/village/archive.ts";
import { indexVillageEpisodes } from "../../src/village/episodes.ts";
import { formVillageTraits } from "../../src/village/formation.ts";
import { createVillageLedger } from "../../src/village/ledger.ts";
import { emptyVillageVisits, planMeeting, planStay } from "../../src/village/visits.ts";
import { value } from "./village.ts";
import {
  field,
  factInput,
  factNewsSource,
  newsInput,
  recordFactOk,
  recordNewsOk,
  residentReader,
} from "./village-archive.ts";
import { baseFoundation, residentId } from "./village-foundation.ts";
import { accountId, resourceId } from "./village-ledgers.ts";
import { NOW } from "./village-outcomes.ts";
import { upbringing } from "./village-traits.ts";
import { meetingRequest, stayRequest } from "./village-visits.ts";

export const METHOD = {
  id: 10,
  steps: [4, 9],
  seconds: 10,
  material: 2,
  amount: 1,
  tool: 1,
  retention: 1800,
  prerequisites: [],
};
export const WHOLE = [
  { index: 1, understood: 4 },
  { index: 2, understood: 9 },
];
const reader = { actor: 2, kind: "READ", technique: 10, quality: 8000 };
export const FIRST = { ...reader, id: 1, at: NOW - 800, alias: 1, ...WHOLE[0] };
export const SECOND = { ...reader, id: 2, at: NOW - 799, alias: 2, ...WHOLE[1] };
export const BEGIN = {
  kind: "PRACTICE",
  actor: 2,
  account: 2,
  technique: 10,
  id: 3,
  at: NOW - 760,
  observers: [],
  quality: 8000,
};
export const WATCH = { student: 0, meeting: 51, quality: 8000, parts: WHOLE };
export const AGAIN = { ...BEGIN, id: 4, at: NOW - 730, observers: [{ ...WATCH, meeting: 50 }] };
export const BASE = [FIRST, SECOND, BEGIN, AGAIN];
export const SHOW = { ...BEGIN, kind: "USE", id: 5, at: NOW - 700, observers: [WATCH] };
export const TEACH = {
  ...WATCH,
  kind: "TEACH",
  meeting: 52,
  id: 6,
  actor: 2,
  technique: 10,
  at: NOW - 650,
};
export const COPY = { ...BEGIN, actor: 0, account: 0, id: 7, kind: "IMITATE", at: NOW - 620 };
export const TRY = { ...COPY, kind: "PRACTICE", id: 8, at: NOW - 590 };
export const USE = { ...TRY, kind: "USE", id: 9, at: NOW - 560 };
export const PASS = { ...TEACH, id: 10, actor: 0, student: 1, meeting: 54, at: NOW - 530 };
export const LEAVE = { kind: "LEAVE", id: 11, actor: 2, at: NOW - 690 };
export const JOB = {
  id: 10,
  goal: 2,
  requires: null,
  grants: null,
  seconds: 120,
  price: 0,
  payee: null,
  tool: 1,
  gain: 0,
  gate: null,
};
const foundation = baseFoundation();

function documents() {
  let archive = emptyVillageArchive();
  const impressions = [];
  for (const [i, gesture] of METHOD.steps.entries()) {
    const at = NOW - 800 + i;
    const common = { readers: [residentReader(2)], visibleAt: at };
    const fields = [
      field({ ...common, attribute: "FLAG", value: 707 }),
      field({ ...common, attribute: "COUNT", value: 10 }),
      field({ ...common, attribute: "TERM", value: i + 1 }),
      field({ ...common, attribute: "VALUE", value: gesture }),
    ];
    const entry = recordFactOk(archive, factInput({ occurredAt: at, fields }));
    const source = factNewsSource(entry.fact.id, "DIRECT", at);
    const copy = recordNewsOk(entry.archive, newsInput({ source, recipient: 2, receivedAt: at }));
    impressions.push({ resident: 2, reportedBy: null, importance: 10000, news: copy.news.id });
    archive = copy.archive;
  }
  return value(indexVillageEpisodes(archive, { formatVersion: 1, impressions }));
}

function contact() {
  let visits = emptyVillageVisits();
  for (const id of [0, 1, 2]) {
    const stay = stayRequest(40 + id, id, 4, "LEISURE", [NOW - 1200, NOW + 1000000]);
    visits = value(planStay(foundation, visits, stay)).visits;
  }
  const meetings = [
    meetingRequest(50, 4, NOW - 740, NOW - 730, [0, 2]),
    meetingRequest(51, 4, NOW - 720, NOW - 700, [0, 2]),
    meetingRequest(52, 4, NOW - 670, NOW - 650, [0, 2]),
    meetingRequest(53, 4, NOW - 580, NOW - 560, [0, 1]),
    meetingRequest(54, 4, NOW - 550, NOW - 530, [0, 1]),
  ];
  for (const meeting of meetings) visits = value(planMeeting(foundation, visits, meeting)).visits;
  return visits;
}

function opening(tool: boolean, supply: number) {
  const accounts = [0, 1, 2].map((id) => ({
    account: accountId(id),
    holder: { kind: "RESIDENT" as const, resident: residentId(id) },
  }));
  const resources = [
    { resource: resourceId(0), kind: "CURRENCY" as const },
    ...[1, 2].map((n) => ({ resource: resourceId(n), kind: "GOODS" as const })),
  ];
  const balances = accounts
    .flatMap(({ account }) => [
      { account, resource: resourceId(0), amount: 20 },
      { account, resource: resourceId(1), amount: account === 0 && !tool ? 0 : 1 },
      { account, resource: resourceId(2), amount: account === 0 ? supply : 10 },
    ])
    .filter((row) => row.amount > 0);
  return value(
    createVillageLedger(foundation, { formatVersion: 1, accounts, resources, balances }),
  );
}

export function school(at = NOW, tool = true, supply = 10) {
  const episodes = documents();
  const visits = contact();
  const formations = [0, 1, 2].map((resident) => {
    const { context, document } = upbringing([], at, resident);
    return value(formVillageTraits(context, document));
  });
  return { foundation, episodes, visits, formations, ledger: opening(tool, supply) };
}

export function curriculum(
  events: readonly unknown[],
  at = NOW,
  catalog: readonly unknown[] = [METHOD],
) {
  return { formatVersion: 1, events, at, catalog };
}

export function personal(result: VillageSkillReplay, resident = 0) {
  const view = result.people.find((row) => row.resident === resident);
  if (!view) throw new Error("Missing synthetic participant");
  return view;
}
export function skill(result: VillageSkillReplay, resident = 0) {
  const first = personal(result, resident).skills[0];
  if (!first) throw new Error("Missing known part");
  return first;
}

export function dependencies(n: number) {
  const methods = Array.from({ length: n }, (_, i) => ({ ...METHOD, id: 30 + i }));
  return [...methods, { ...METHOD, prerequisites: methods.map((row) => row.id) }];
}
