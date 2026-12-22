/** Validate historical group boundaries and bind each directed relationship to its dated cut. */
import type { Instant } from "./calendar.ts";
import type { Journal, Member, Norm, Scope, VillageCustomContext } from "./custom-schema.ts";
import { familyAt } from "./family.ts";
import { checkVillageVisits } from "./visits.ts";

function unique(rows: readonly { id: number }[]) {
  return new Set(rows.map((row) => row.id)).size === rows.length;
}

function period<T extends { until: number | null }>(
  rows: T[],
  key: (row: T) => string,
  start: (row: T) => number,
) {
  const ends = new Map<string, number>();
  for (const row of rows.toSorted((a, b) => start(a) - start(b))) {
    const index = key(row);
    const until = row.until ?? Number.MAX_SAFE_INTEGER;
    if (start(row) >= until || start(row) < (ends.get(index) ?? 0)) return false;
    ends.set(index, until);
  }
  return true;
}

function validReferences(input: Journal) {
  const { practices, memberships, norms, occasions } = input;
  const byId = new Map(practices.map((p) => [p.id, p]));
  const dates = new Set(occasions.map((o) => o.at));
  if (![practices, memberships, norms, occasions].every(unique)) return false;
  if (dates.size !== occasions.length || !norms.every((n) => byId.has(n.practice))) return false;
  return occasions.every((o) => {
    const practice = byId.get(o.practice);
    if (!practice || o.other === input.resident) return false;
    return (o.other !== null) === (practice.kind === "RECONCILE");
  });
}

export function validJournal(input: Journal) {
  const memberKey = (row: Member) => [row.group, row.resident].join(":");
  const normKey = (row: Norm) => [row.group, row.practice].join(":");
  return (
    validReferences(input) &&
    period(input.memberships, memberKey, (m) => m.from) &&
    period(input.norms, normKey, (n) => n.since)
  );
}

export function active(scope: Scope, resident: number, at: number) {
  return at < (scope.departures.get(resident) ?? Number.MAX_SAFE_INTEGER);
}

export function member(scope: Scope, group: number, resident: number, at: number) {
  if (!active(scope, resident, at)) return;
  const rows = scope.members.get([group, resident].join(":"));
  return rows?.find((row) => row.from <= at && (row.until === null || at < row.until));
}

export function shared(scope: Scope, model: number, at: number) {
  const groups = scope.input.memberships.filter(
    (row) =>
      row.resident === scope.input.resident &&
      member(scope, row.group, row.resident, at)?.id === row.id &&
      member(scope, row.group, model, at),
  );
  return groups.map((row) => row.group).sort((a, b) => a - b);
}

export function relationship(scope: Scope, from: number, to: number, at: number) {
  return scope.links.get([from, to, at].join(":"));
}

function indexContext(scope: Scope) {
  for (const rel of scope.context.relationships) {
    const k = [rel.resident, rel.other, rel.at].join(":");
    if (scope.links.has(k)) return false;
    scope.links.set(k, rel);
  }
  for (const row of scope.context.skills.receipts) {
    if (row.kind === "LEAVE" && row.reason === null) scope.departures.set(row.actor, row.at);
  }
  return indexMemberships(scope);
}

function indexMemberships(scope: Scope) {
  for (const row of scope.input.memberships) {
    if (scope.context.foundation.identities.residents[row.resident]?.id !== row.resident)
      return false;
    if (!active(scope, row.resident, row.from)) return false;
    const k = [row.group, row.resident].join(":");
    const members = scope.members.get(k) ?? [];
    members.push(row);
    scope.members.set(k, members);
  }
  return scope.input.norms.every((n) => member(scope, n.group, n.founder, n.since));
}

export function openScope(
  context: VillageCustomContext,
  input: Journal,
  at: Instant,
): Scope | null {
  if (!Number.isSafeInteger(at) || at < 0 || context.skills.at < at) return null;
  const person = context.skills.people.find((p) => p.resident === input.resident);
  if (!person || !familyAt(context.family, input.resident, at)) return null;
  if (!checkVillageVisits(context.foundation, context.visits).ok) return null;
  const norms = new Map(input.norms.map((n) => [n.id, n]));
  const scope: Scope = {
    context,
    input,
    person,
    norms,
    links: new Map(),
    departures: new Map<number, number>(),
    members: new Map<string, Member[]>(),
  };
  return indexContext(scope) ? scope : null;
}

export function ownMemberships(scope: Scope, at: Instant) {
  const own = scope.input.memberships.filter(
    (m) => m.resident === scope.input.resident && m.from <= at,
  );
  return own
    .sort((a, b) => a.from - b.from || a.id - b.id)
    .map((m) => ({ ...m, until: m.until !== null && m.until <= at ? m.until : null }));
}
