/** Real MEN-03 choices and personal receipts for the MEN-05 controls. */
import type { VillageArchive } from "../../src/village/archive.ts";
import { projectVillageOutcomes } from "../../src/village/outcomes.ts";
import { villageValuesAt } from "../../src/village/values.ts";
import { instant, value } from "./village.ts";
import {
  factInput,
  field,
  factNewsSource,
  recordFactOk,
  recordNewsOk,
  newsInput,
  residentId,
  residentReader,
} from "./village-archive.ts";
import { valueOfFirst } from "./village-goals.ts";
import { NOW, INPUT, CLASS, poll, scene } from "./village-outcomes.ts";
import { DRAW, POLICY } from "./village-risk.ts";
import { experience, history } from "./village-values.ts";

export { DRAW, NOW };
export const WORD = {
  formatVersion: 1,
  resident: 0,
  since: NOW - 100,
  id: 51,
  friend: 1,
  conviction: 80,
};
export const PLAN = { formatVersion: 1, principle: WORD, risk: POLICY, keep: 10, violate: 20 };
export const WARNING = { flag: 7050, at: NOW, cause: 1, code: 2, amount: 360 };
export const BREACH = { flag: 7051, at: NOW, cause: 17, code: 20, amount: 1 };
export const ATTEMPT = { ...BREACH, flag: 7052, at: NOW + 10, code: 9 };
export const REJECTION = { ...ATTEMPT, flag: 7053, at: NOW + 30 };
export const ACCEPTANCE = { ...REJECTION, flag: 7054 };

type Notice = {
  flag: number;
  at: number;
  cause: number;
  code: number;
  amount: number;
  delivered?: number;
  recipient?: number;
  actor?: number;
  importance?: number;
  observed?: boolean;
};
interface Impression {
  news: number;
  resident: number;
  importance: number;
  reportedBy: null;
}

function deliver(archive: VillageArchive, notice: Notice, items: Impression[]) {
  const { at: time, flag, cause, code, amount } = notice;
  const role = notice.recipient ?? 0;
  const common = {
    visibleAt: time,
    readers: [residentReader(role)],
    subject: { kind: "RESIDENT" as const, resident: residentId(notice.actor ?? 0) },
  };
  const entry = recordFactOk(
    archive,
    factInput({
      occurredAt: time,
      fields: [
        field({ ...common, attribute: "FLAG", value: flag }),
        field({ ...common, attribute: "COUNT", value: cause }),
        field({ ...common, attribute: "TERM", value: 51 }),
        field({ ...common, attribute: "VALUE", value: code }),
        field({ ...common, attribute: "AMOUNT", value: amount }),
      ],
    }),
  );
  const source = factNewsSource(entry.fact.id, notice.observed ? "SEEN" : "DIRECT", time);
  const result = recordNewsOk(
    entry.archive,
    newsInput({ source, recipient: role, receivedAt: notice.delivered ?? time }),
  );
  items.push({
    news: result.news.id,
    resident: role,
    importance: notice.importance ?? 8000,
    reportedBy: null,
  });
  return result.archive;
}
interface Controls {
  reward?: number;
  urgent?: boolean;
  duplicate?: boolean;
  at?: number;
}

function task(id: number, gain: number) {
  return { id, source: "TASK", steps: [{ ...CLASS, id, gain }] };
}
export function moralScene(notices: Notice[] = [], settings: Controls = {}) {
  const at = settings.at ?? NOW;
  const { context, home } = scene(poll(), {
    count: settings.duplicate ? 2 : 1,
    at,
    urgent: settings.urgent ?? false,
  });
  const personal = history(
    [experience("ATTACHMENT", 10000, { kind: "PERSON", id: 2 })],
    0,
    NOW - 750,
  );
  const rows: Impression[] = [];
  const archive = notices.reduce(
    (source, notice) => deliver(source, notice, rows),
    personal.context.archive,
  );
  const values = value(
    villageValuesAt({ formation: context.formation, archive }, personal.document, instant(at)),
  );
  const gain = 100 + (settings.reward ?? 25);
  const plans = [task(10, 97), task(20, gain)];
  if (settings.duplicate) plans.push(task(21, gain));
  const outlook = value(projectVillageOutcomes(context, { ...INPUT, at, plans }));
  const impressions = { formatVersion: 1, impressions: rows };
  return { body: valueOfFirst(home).body, context: { archive, impressions, values, outlook } };
}

export const withConviction = (conviction: number) => ({
  ...PLAN,
  principle: { ...WORD, conviction },
});

export function reopened(document: unknown) {
  return JSON.parse(JSON.stringify(document)) as unknown;
}
