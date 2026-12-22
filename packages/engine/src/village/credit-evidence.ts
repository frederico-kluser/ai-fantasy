/** Only the lender's dated, readable ARQ-01 copies can enter the next relationship limit. */
import { projectVillageArchive, type ProjectedNews } from "./archive.ts";
import { parseVillageArchive } from "./archive-schema.ts";
import type { Knowledge, Proposal, VillageCreditContext } from "./credit-schema.ts";

const signals = ["PAID", "LATE", "CREDITOR_LOSS", "DEBTOR_LOSS", "RUMOR"] as const;
const changes = { PAID: 5, LATE: -5, CREDITOR_LOSS: -5, DEBTOR_LOSS: -3, RUMOR: 2 };

function firsthand(copy: ProjectedNews) {
  return (
    copy.lineage.depth === 0 &&
    copy.perception.perspective === "DIRECT" &&
    copy.perception.observer === copy.receipt.resident
  );
}

function classify(copy: ProjectedNews, kind: string | undefined, code: number) {
  const signal = signals[code - 1];
  if (signal === "RUMOR") return signal;
  if (signal === "PAID" && (kind === "SPEECH" || !firsthand(copy))) return "RUMOR";
  if (!firsthand(copy)) return null;
  if (signal === "PAID") return kind === "PAYMENT" ? signal : null;
  return kind === "OCCURRENCE" ? signal : null;
}

function notice(copy: ProjectedNews, debtor: number, kind: string | undefined): Knowledge | null {
  if (copy.claims.length !== 4 || copy.claims.some((item) => item.origin !== "DIRECT_HISTORY"))
    return null;
  const items = new Map(copy.claims.map((item) => [item.attribute, item.value]));
  if (items.get("FLAG") !== 806 || items.get("TERM") !== debtor) return null;
  const cause = items.get("COUNT") ?? 0;
  const signal = classify(copy, kind, items.get("VALUE") ?? 0);
  if (!signal || cause <= 0) return null;
  return { at: copy.receipt.receivedAt, cause, signal };
}

/** Keep one vote per observed cause. Contradictory copies cannot multiply a signal. */
export function knowledge(ctx: VillageCreditContext, p: Proposal): Knowledge[] | null {
  const checked = parseVillageArchive(ctx.archive);
  if (!checked.ok) return null;
  const observer = { kind: "RESIDENT", resident: p.creditor.resident } as const;
  const view = projectVillageArchive(checked.value, { observer, at: ctx.exchange.at });
  if (!view.ok) return null;
  const kinds = new Map(view.value.facts.map((row) => [row.alias, row.kind]));
  const known = new Map<number, Knowledge>();
  function kindOf(row: ProjectedNews) {
    return row.occurrence === null ? undefined : kinds.get(row.occurrence);
  }
  for (const row of view.value.news) {
    const seen = notice(row, p.debtor.resident, kindOf(row));
    if (!seen) continue;
    const prior = known.get(seen.cause);
    if (prior && prior.signal !== seen.signal) return null;
    if (!prior || prior.at > seen.at) known.set(seen.cause, seen);
  }
  return [...known.values()].sort((a, b) => a.at - b.at || a.cause - b.cause);
}

export function riskOf(ctx: VillageCreditContext, p: Proposal) {
  const { risk } = ctx;
  if (risk.resident !== p.creditor.resident || risk.at !== ctx.exchange.at) return null;
  const row = risk.options.find((item) => item.source === "TASK" && item.id === p.task);
  if (!row || row.reason !== null) return null;
  const { downside, penalty, expected } = row;
  if (downside === null || penalty === null || expected === null) return null;
  return { task: p.task, downside, penalty, expected };
}

export function ceiling(
  p: Proposal,
  free: number,
  exposure: number,
  evidence: Knowledge[],
  cost: number,
) {
  const { policy } = p;
  if (policy.kind === "CASH") return free;
  const history = evidence.reduce((value, row) => value + changes[row.signal], 0);
  const adjusted = policy.kind === "KNOWN" ? policy.limit + history - cost : policy.limit;
  return Math.min(free, Math.max(0, adjusted - exposure));
}
