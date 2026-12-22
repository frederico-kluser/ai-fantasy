/** A group label or a hearsay report cannot manufacture an individual expectation of punishment. */
import { canonicalize } from "../session/canonical.ts";
import { projectVillageArchive, type ProjectedFact, type ProjectedNews } from "./archive.ts";
import { parseVillageArchive } from "./archive-schema.ts";
import type { Instant } from "./calendar.ts";
import { warning, type Norm, type Notice, type Scope } from "./custom-schema.ts";
import { member } from "./custom-scope.ts";

function personal(copy: ProjectedNews, resident: number) {
  const { lineage, perception, claims, receipt } = copy;
  if (lineage.depth !== 0 || perception.perspective !== "DIRECT") return false;
  if (perception.observer !== resident || perception.perceivedAt !== receipt.receivedAt)
    return false;
  return (
    claims.length === 5 &&
    claims.every(
      (item) =>
        item.origin === "DIRECT_HISTORY" &&
        item.subject?.kind === "RESIDENT" &&
        item.subject.resident === resident,
    )
  );
}

function message(copy: ProjectedNews, resident: number) {
  if (!personal(copy, resident)) return null;
  const fields = new Map(copy.claims.map((c) => [c.attribute, c.value]));
  if (fields.get("FLAG") !== 8801) return null;
  const result = warning.safeParse({
    norm: fields.get("COUNT"),
    issuer: fields.get("TERM"),
    cost: fields.get("AMOUNT"),
    cause: fields.get("VALUE"),
  });
  return result.success ? result.data : null;
}

function current(rule: Norm, at: number) {
  return rule.since <= at && (rule.until === null || at < rule.until);
}

function local(scope: Scope, copy: ProjectedNews): Notice | null {
  const { resident } = scope.input;
  const note = message(copy, resident);
  if (!note || note.issuer === resident) return null;
  const at = copy.receipt.receivedAt;
  const rule = scope.norms.get(note.norm);
  if (!rule || !current(rule, at)) return null;
  const { group, practice, founder, since, expected } = rule;
  const receiver = member(scope, group, resident, at);
  const sender = member(scope, group, note.issuer, at);
  if (!receiver || !sender) return null;
  return {
    ...note,
    at,
    group,
    practice,
    founder,
    since,
    expected,
    membership: receiver.id,
    senderMembership: sender.id,
  };
}

function consistent(rows: Notice[]) {
  const contacts = new Map<string, string>();
  const causes = new Map<number, Notice>();
  for (const row of rows) {
    const key = [row.at, row.norm].join(":");
    const prior = causes.get(row.cause);
    const seen = contacts.get(key);
    if (prior && canonicalize(prior) !== canonicalize(row)) return null;
    if (seen && seen !== canonicalize(row)) return null;
    causes.set(row.cause, row);
    contacts.set(key, canonicalize(row));
  }
  return [...causes.values()].sort((a, b) => a.at - b.at || a.norm - b.norm);
}

// A private copy can differ from its fact. Only an exact contemporaneous receipt carries pressure.
function matches(fact: ProjectedFact, copy: ProjectedNews) {
  if (fact.occurredAt !== copy.receipt.receivedAt) return false;
  return copy.claims.every((claim) =>
    fact.fields.some((field) => field.attribute === claim.attribute && field.value === claim.value),
  );
}

export function notices(scope: Scope, at: Instant) {
  const parsed = parseVillageArchive(scope.context.archive);
  if (!parsed.ok) return null;
  const observer = { kind: "RESIDENT" as const, resident: scope.input.resident };
  const result = projectVillageArchive(parsed.value, { observer, at });
  if (!result.ok) return null;
  const official = new Map(
    result.value.facts
      .filter(
        (f) =>
          (f.kind === "OCCURRENCE" || f.kind === "OBSERVATION") &&
          f.author.kind === "AUTHORITY" &&
          f.author.authority === "ENGINE",
      )
      .map((f) => [f.alias, f]),
  );
  const rows: Notice[] = [];
  for (const copy of result.value.news) {
    const fact = copy.occurrence === null ? undefined : official.get(copy.occurrence);
    if (!fact || !matches(fact, copy)) continue;
    const note = local(scope, copy);
    if (note) rows.push(note);
  }
  return consistent(rows);
}

function applicable(scope: Scope, note: Notice, at: number, witnesses: number[]) {
  const { group, issuer } = note;
  const rule = scope.norms.get(note.norm);
  if (!rule || !current(rule, at)) return false;
  if (member(scope, group, scope.input.resident, at)?.id !== note.membership) return false;
  if (member(scope, group, issuer, at)?.id !== note.senderMembership) return false;
  return witnesses.some((id) => member(scope, group, id, at));
}

export function pressures(
  scope: Scope,
  latest: Map<number, Notice>,
  at: number,
  practice: number,
  witnesses: number[],
) {
  return [...latest.values()]
    .filter((note) => note.practice === practice && applicable(scope, note, at, witnesses))
    .sort((a, b) => a.norm - b.norm);
}
