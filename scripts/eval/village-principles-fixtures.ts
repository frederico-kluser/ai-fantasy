/** Paired private opportunities, actual observations and an optional JSON boundary for MEN-05. */
import {
  consolidateArchiveFact,
  recordArchiveNews,
  parseVillageArchive,
  type ArchiveField,
  type VillageArchive,
  type VillagePrincipleRequest,
} from "@ai-fantasy/engine";
import { instantOf, must, residentOf } from "./village-encounter-fixtures.ts";
import { grid, missionContext, POLICY, START } from "./village-risk-fixtures.ts";

export const WORD = {
  formatVersion: 1,
  resident: 0,
  id: 51,
  since: START - 100,
  friend: 1,
  conviction: 80,
} as const;
const warning = { flag: 7050, at: START, received: START, cause: 1, code: 2, amount: 360 };
const action = { ...warning, flag: 7051, cause: 17, code: 20, amount: 1 };
const offer = { ...action, flag: 7052, at: START + 10, received: START + 10, code: 9 };
const refusal = { ...offer, flag: 7053, at: START + 20, received: START + 30 };
export const ORDINARY: (typeof warning)[] = [];
export const DANGER = [warning];
export const HIDDEN = [{ ...warning, received: START + 1 }];
export const HISTORY = [warning, action, offer, refusal];

interface Impression {
  news: number;
  resident: number;
  importance: number;
  reportedBy: null;
}

function append(archive: VillageArchive, notice: typeof warning, impressions: Impression[]) {
  const resident = residentOf(0);
  const at = instantOf(notice.at);
  const labels = ["FLAG", "TERM", "COUNT", "VALUE", "AMOUNT"] as const;
  const data = [notice.flag, WORD.id, notice.cause, notice.code, notice.amount];
  const fields = labels.map((attribute, index): ArchiveField => ({
    attribute,
    value: data[index] ?? 0,
    visibleAt: at,
    origin: "DIRECT_HISTORY",
    subject: { kind: "RESIDENT", resident },
    cause: null,
    readers: [{ kind: "RESIDENT", resident }],
  }));
  const fact = must(
    consolidateArchiveFact(archive, {
      kind: "OBSERVATION",
      occurredAt: at,
      consolidatedAt: at,
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants: [resident],
      causes: [],
      fields,
    }),
  );
  const copy = must(
    recordArchiveNews(fact.archive, {
      source: { kind: "FACT", fact: fact.fact.id, perspective: "DIRECT", perceivedAt: at },
      receipt: { resident, receivedAt: instantOf(notice.received) },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    }),
  );
  impressions.push({ news: copy.news.id, resident, importance: 8000, reportedBy: null });
  return copy.archive;
}

export function reopened(document: unknown, replay: boolean): unknown {
  return replay ? JSON.parse(JSON.stringify(document)) : document;
}

/** Keep every offer and the profile fixed while changing only conviction. */
export function request(conviction: number): VillagePrincipleRequest {
  return {
    formatVersion: 1,
    principle: { ...WORD, conviction },
    risk: POLICY,
    keep: 10,
    violate: 20,
  };
}

/** Build both offers from MEN-03 and the attachment to the dependent from PSI-05. */
export function opportunities(replay = false, urgent = false) {
  const original = missionContext(replay, false, urgent);
  const forecast = grid(2, replay, urgent);
  return (notices: (typeof warning)[], reward = 25) => {
    const rows: Impression[] = [];
    const seen = notices.reduce(
      (archive, notice) => append(archive, notice, rows),
      original.archive,
    );
    const archive = must(parseVillageArchive(reopened(seen, replay)));
    const impressions = reopened({ formatVersion: 1, impressions: rows }, replay);
    const { outlook } = forecast([100, 100 + reward]);
    return { outlook, archive, impressions, values: original.values };
  };
}
