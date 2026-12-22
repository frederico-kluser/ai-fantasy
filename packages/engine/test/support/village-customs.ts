/** Real teaching, directed trust, care, attention and private notices for CUL-01. */
import { emptyVillageArchive, type VillageArchive } from "../../src/village/archive.ts";
import { villageRelationshipAt } from "../../src/village/relationships.ts";
import { replayVillageSkills } from "../../src/village/skills.ts";
import { planMeeting } from "../../src/village/visits.ts";
import { instant, value } from "./village.ts";
import {
  field,
  factInput,
  factNewsSource,
  newsInput,
  recordFactOk,
  recordNewsOk,
  residentId,
  residentReader,
} from "./village-archive.ts";
import { NOW } from "./village-outcomes.ts";
import { relationContext, versions } from "./village-relationships.ts";
import { AGAIN, BASE, TEACH, TRY, curriculum, school } from "./village-skills.ts";
import { upbringing } from "./village-traits.ts";
import { meetingRequest } from "./village-visits.ts";

export const EARLY = NOW - 200;
export const LATER = NOW - 100;
export const MOVE = NOW - 150;
export const PRACTICE = { id: 1, kind: "GESTURE", technique: 10, index: 2, gesture: 9 };
export const LOCAL = {
  id: 1,
  group: 7,
  practice: 1,
  founder: 2,
  since: 1,
  until: null,
  expected: "DO",
};
export const RIVAL = { ...LOCAL, id: 2, group: 8, founder: 1, expected: "REFUSE" };
export const MEMBER = { id: 1, group: 7, resident: 0, from: 0, until: null };
export const OTHER = { ...MEMBER, id: 3, resident: 1, group: 8 };
export const BOTH = [
  MEMBER,
  { ...MEMBER, id: 2, resident: 2 },
  OTHER,
  { ...OTHER, id: 4, resident: 0 },
];
export const FIRST = { id: 1, meeting: 90, at: EARLY, other: null, practice: 1 };
export const JOURNAL = {
  formatVersion: 1,
  resident: 0,
  practices: [PRACTICE],
  memberships: BOTH,
  norms: [LOCAL, RIVAL],
  occasions: [FIRST, { ...FIRST, id: 2, at: LATER }],
};
export const THREAT = { norm: 1, issuer: 2, at: NOW - 300, cost: 5, cause: 1 };
export const WITHDRAW = { ...THREAT, at: MOVE, cost: 0, cause: 2 };
export const OPPOSITE = { ...THREAT, norm: 2, issuer: 1, cause: 3 };
export const DISLIKE = [...BASE, TEACH, { ...TRY, quality: 2000 }];

type Notice = typeof THREAT & {
  fragment?: boolean;
  outsider?: boolean;
  hearer?: number;
  issuedAt?: number;
};
function record(archive: VillageArchive, item: Notice) {
  const { at, norm, issuer, cost, cause, hearer = 0 } = item;
  const common = {
    visibleAt: at,
    readers: [residentReader(hearer)],
    subject: { kind: "RESIDENT" as const, resident: residentId(hearer) },
  };
  const fields = [
    field({ ...common, attribute: "FLAG", value: 8801 }),
    field({ ...common, attribute: "COUNT", value: norm }),
    field({ ...common, attribute: "TERM", value: issuer }),
    field({ ...common, attribute: "AMOUNT", value: cost }),
    field({ ...common, attribute: "VALUE", value: cause }),
  ];
  const author = item.outsider
    ? { kind: "RESIDENT" as const, resident: residentId(issuer) }
    : { kind: "AUTHORITY" as const, authority: "ENGINE" as const };
  const entry = recordFactOk(
    archive,
    factInput({ occurredAt: item.issuedAt ?? at, fields, author }),
  );
  const source = factNewsSource(entry.fact.id, item.fragment ? "SEEN" : "DIRECT", at);
  return recordNewsOk(entry.archive, newsInput({ source, recipient: hearer, receivedAt: at }))
    .archive;
}

export function link(resident: number, other: number, at: number, blocked = false, trust = 4000) {
  const archive = blocked
    ? relationContext([{ flag: 8020, term: 0, at, resident, other }]).archive
    : emptyVillageArchive();
  const pair = { formatVersion: 1, resident, other, since: 0, trust, disputes: [], promises: [] };
  return value(
    villageRelationshipAt({ archive, claims: versions(), exchanges: [] }, pair, instant(at)),
  );
}

export function customs(notices: Notice[] = [], events: readonly unknown[] = DISLIKE, at = NOW) {
  const opened = school(at);
  const request = meetingRequest(90, 4, NOW - 400, NOW + 5000, [0, 1, 2]);
  const visits = value(planMeeting(opened.foundation, opened.visits, request)).visits;
  const skills = value(replayVillageSkills({ ...opened, visits }, curriculum(events, at)));
  const archive = notices.reduce(record, emptyVillageArchive());
  const { family } = upbringing([], at).context;
  const relationships = [link(0, 2, TEACH.at), link(0, 2, AGAIN.at)];
  return { foundation: opened.foundation, visits, skills, archive, family, relationships };
}

export function changedCopy() {
  const original = customs([THREAT]);
  const news = original.archive.news.map((row) => ({
    ...row,
    claims: row.claims.map((c) => (c.attribute === "AMOUNT" ? { ...c, value: 9 } : c)),
  }));
  return { ...original, archive: { ...original.archive, news } };
}
