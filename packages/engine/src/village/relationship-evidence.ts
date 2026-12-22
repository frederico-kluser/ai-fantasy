/** Personal inputs only. Intention, private scores, archive diagnoses and plans never enter a view. */
import { canonicalize } from "../session/canonical.ts";
import { projectVillageArchive, type ProjectedNews } from "./archive.ts";
import { parseVillageArchive } from "./archive-schema.ts";
import type { Instant } from "./calendar.ts";
import { readVillageExchange } from "./exchanges.ts";
import type { VillageConscience } from "./principles.ts";
import type {
  Event,
  Hearing,
  Notice,
  OwnRepair,
  Pair,
  Review,
  Topic,
  VillageRelationshipContext,
} from "./relationship-schema.ts";

export const CLOSE = 8020;
export const OPEN = 8021;
export const MEDIATOR = 8022;
export const ACCEPT = 8023;
export const REFUSE = 8024;
export const FORGIVE = 8025;
export const RECEIPT = 8026;

function personal(row: ProjectedNews, pair: Pair) {
  if (row.lineage.depth !== 0 || row.perception.perspective !== "DIRECT") return false;
  if (row.perception.perceivedAt < pair.since) return false;
  if (row.perception.observer !== pair.resident || row.claims.length !== 4) return false;
  return row.claims.every(
    (claim) =>
      claim.origin === "DIRECT_HISTORY" &&
      claim.subject?.kind === "RESIDENT" &&
      claim.subject.resident === pair.resident,
  );
}

function decision(row: ProjectedNews, pair: Pair): Notice | null {
  if (!personal(row, pair)) return null;
  const at = row.receipt.receivedAt;
  const observedAt = row.perception.perceivedAt;
  const fields = new Map(row.claims.map((item) => [item.attribute, item.value]));
  const flag = fields.get("FLAG") ?? -1;
  if (flag < CLOSE || flag > RECEIPT || fields.get("AMOUNT") !== pair.other) return null;
  const get = (attribute: "TERM" | "VALUE") => fields.get(attribute) ?? -1;
  const key = get("TERM");
  const code = get("VALUE");
  if (Math.min(key, code) < 0) return null;
  if (observedAt !== at && flag !== RECEIPT) return null;
  return { kind: "DECISION", at, observedAt, flag, key, code };
}

function decisions(archive: unknown, pair: Pair, at: Instant) {
  const parsed = parseVillageArchive(archive);
  if (!parsed.ok) return null;
  const observer = { kind: "RESIDENT" as const, resident: pair.resident };
  const projected = projectVillageArchive(parsed.value, { observer, at });
  if (!projected.ok) return null;
  const commits = new Set(
    projected.value.facts
      .filter(
        (fact) =>
          (fact.kind === "OBSERVATION" || fact.kind === "OCCURRENCE") &&
          fact.author.kind === "AUTHORITY" &&
          fact.author.authority === "ENGINE",
      )
      .map((fact) => fact.alias),
  );
  const rows: Notice[] = [];
  for (const copy of projected.value.news) {
    if (copy.occurrence === null || !commits.has(copy.occurrence)) continue;
    const item = decision(copy, pair);
    if (item) rows.push(item);
  }
  return rows;
}

function hearings(ctx: VillageRelationshipContext, pair: Pair, at: Instant) {
  const rows = new Map<string, Hearing>();
  for (const exchange of ctx.exchanges) {
    const result = readVillageExchange(exchange, { resident: pair.resident, at });
    if (!result.ok) return null;
    const view = result.value;
    if (!view?.content || view.perspective !== "DIRECT" || view.at < pair.since) continue;
    const key = exchange.meeting;
    const code = exchange.archiveFact;
    const id = [key, code].join(":");
    const previous = rows.get(id);
    if (previous && canonicalize(previous.view) !== canonicalize(view)) return null;
    rows.set(id, { kind: "HEARD", key, code, view, at: view.at });
  }
  return [...rows.values()];
}

function revisions(ctx: VillageRelationshipContext, pair: Pair, topic: Topic, at: Instant) {
  const key = topic.proposition;
  const input = { resident: pair.resident, proposition: key, at };
  const cuts = ctx.claims.revisionTimes(input);
  if (!cuts.ok) return null;
  const rows: Review[] = [];
  for (const time of cuts.value) {
    if (time < pair.since) continue;
    const viewed = ctx.claims.read({ ...input, at: time });
    if (!viewed.ok) return null;
    rows.push({ kind: "BELIEF", at: time, key, code: 0, topic, review: viewed.value });
  }
  return rows;
}

function priority(item: Event) {
  if (item.kind === "BELIEF") return 0;
  if (item.kind === "HEARD") return 2;
  return item.flag <= MEDIATOR ? 1 : item.flag;
}

function compare(a: Event, b: Event) {
  return a.at - b.at || priority(a) - priority(b) || a.key - b.key || a.code - b.code;
}

function validContact(rows: readonly Notice[]) {
  const controls = new Map<Instant, Notice>();
  for (const item of rows) {
    if (item.flag > MEDIATOR) continue;
    const previous = controls.get(item.at);
    if (previous && canonicalize(item) !== canonicalize(previous)) return false;
    controls.set(item.at, item);
  }
  return true;
}

/** Sort by the time of receipt. No inspection of future versions or undelivered acts. */
export function evidence(ctx: VillageRelationshipContext, pair: Pair, at: Instant) {
  const personal = decisions(ctx.archive, pair, at);
  const spoken = hearings(ctx, pair, at);
  if (!personal || !spoken || !validContact(personal)) return null;
  const rows: Event[] = [...personal, ...spoken];
  for (const topic of pair.disputes) {
    const changes = revisions(ctx, pair, topic, at);
    if (!changes) return null;
    for (const row of changes) rows.push(row);
  }
  return rows.sort(compare);
}

function known(entry: VillageConscience["breaches"][number], at: Instant): OwnRepair {
  const record: OwnRepair = {
    cause: entry.cause,
    at: entry.at,
    attempt: null,
    offeredAt: null,
    answer: null,
    answeredAt: null,
  };
  const offer = entry.repair;
  if (!offer || offer.at > at) return record;
  record.attempt = offer.attempt;
  record.offeredAt = offer.at;
  if (offer.answeredAt !== null && offer.answeredAt <= at) {
    record.answer = offer.answer;
    record.answeredAt = offer.answeredAt;
  }
  return record;
}

/** A later author snapshot may be reused only after clipping each private delivery separately. */
export function ownRepairs(conscience: VillageConscience | undefined, pair: Pair, at: Instant) {
  if (conscience?.resident !== pair.resident || conscience.friend !== pair.other) return [];
  return conscience.breaches
    .filter((row) => row.at >= pair.since && row.at <= at)
    .map((row) => known(row, at));
}
