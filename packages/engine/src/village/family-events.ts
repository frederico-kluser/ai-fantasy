/** Chronological replay of independent family roles (VID-04, ADR 0050). */
import type { Instant } from "./calendar.ts";
import { addParentEdge, parentAgeFailure, type ParentGraph } from "./family-graph.ts";
import type {
  FamilyError,
  FamilyErrorCode,
  FamilyEvent,
  FamilyLink,
  FamilyView,
  VillageFamily,
} from "./family-types.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";
import { knownBirthInstant } from "./life-birth.ts";
import type { VillageLifeState } from "./life-types.ts";

/** Scratch indices for one replay, discarded in full on any refusal. */
export interface RoleHistory {
  readonly graph: ParentGraph;
  readonly active: Map<VillageFactId, FamilyLink>;
  readonly roles: Set<string>;
  readonly seen: Set<VillageFactId>;
  previous?: FamilyEvent;
}

/** New events at the same instant follow stable fact ids. */
export function compareEvents(a: FamilyEvent, b: FamilyEvent): number {
  return a.at - b.at || a.fact - b.fact;
}

function roleKey(link: FamilyLink): string {
  const { kind, source, target } = link;
  return kind === "COHABITATION" && target < source
    ? `${kind}:${target}:${source}`
    : `${kind}:${source}:${target}`;
}

function existsAt(life: VillageLifeState, resident: ResidentId, at: Instant): boolean {
  const row = life.residents[resident];
  if (row === undefined) return false;
  const birth = knownBirthInstant(row.birth);
  return birth === null || birth <= at;
}

function openRole(
  life: VillageLifeState,
  history: RoleHistory,
  link: FamilyLink,
): FamilyErrorCode | null {
  const { kind, source, target } = link;
  if (!existsAt(life, source, link.at) || !existsAt(life, target, link.at)) {
    return "UNKNOWN_RESIDENT";
  }
  if (source === target) return "SELF_LINK";
  const key = roleKey(link);
  if (history.roles.has(key)) return "DUPLICATE_BOND";
  if (kind === "ADOPTION" || kind === "LEGAL_PARENT") {
    if (!addParentEdge(history.graph, source, target)) return "FAMILY_CYCLE";
    const age = parentAgeFailure(life, source, link.at);
    if (age !== null) return age;
  }
  history.active.set(link.fact, link);
  history.roles.add(key);
  return null;
}

function closeRole(history: RoleHistory, fact: VillageFactId): FamilyErrorCode | null {
  const link = history.active.get(fact);
  if (link === undefined) return "INACTIVE_LINK";
  history.active.delete(fact);
  history.roles.delete(roleKey(link));
  return null;
}

function applyRole(
  life: VillageLifeState,
  history: RoleHistory,
  event: FamilyEvent,
): FamilyErrorCode | null {
  if (history.seen.has(event.fact)) return "FACT_CONFLICT";
  if (history.previous !== undefined && compareEvents(history.previous, event) >= 0) {
    return "PAST_EVENT";
  }
  history.seen.add(event.fact);
  history.previous = event;
  return event.kind === "END" ? closeRole(history, event.link) : openRole(life, history, event);
}

/** Replay a canonical batch in its closed observation window. */
export function replayRoles(
  life: VillageLifeState,
  history: RoleHistory,
  events: readonly FamilyEvent[],
  since: Instant,
  until: Instant,
): FamilyError | null {
  for (const event of events) {
    const fact = event.fact;
    if (event.at < since) return { code: "PAST_EVENT", fact };
    if (event.at > until) return { code: "FUTURE_EVENT", fact };
    const code = applyRole(life, history, event);
    if (code !== null) return { code, fact };
  }
  return null;
}

function activeAt(events: readonly FamilyEvent[], at: Instant): FamilyLink[] {
  const ended = new Set<VillageFactId>();
  const links: FamilyLink[] = [];
  for (const event of events) {
    if (event.at > at) break;
    if (event.kind === "END") ended.add(event.link);
    else links.push(event);
  }
  return links.filter((link) => !ended.has(link.fact));
}

function byId(a: ResidentId, b: ResidentId): number {
  return a - b;
}

/**
 * Inspect family roles at a closed instant. Returns null outside the cohort
 * or history. This is an engine view, never a grant of knowledge to an NPC.
 */
export function familyAt(
  family: VillageFamily,
  resident: ResidentId,
  at: Instant,
): FamilyView | null {
  if (!Number.isSafeInteger(at) || at < family.since || at > family.instant) return null;
  const future = new Set(family.arrivals?.filter((row) => row.at > at).map((row) => row.resident));
  if (family.variation[resident] === undefined || future.has(resident)) return null;
  const roles = activeAt(family.events, at);
  const incoming = (kind: FamilyLink["kind"]) =>
    roles
      .filter((link) => link.kind === kind && link.target === resident)
      .map((link) => link.source)
      .sort(byId);
  const outgoing = (kind: FamilyLink["kind"]) =>
    roles
      .filter((link) => link.kind === kind && link.source === resident)
      .map((link) => link.target)
      .sort(byId);
  return {
    parents: family.ancestry.filter((bond) => bond.child === resident).map((bond) => bond.parent),
    children: family.ancestry
      .filter((bond) => bond.parent === resident && !future.has(bond.child))
      .map((bond) => bond.child),
    adopters: incoming("ADOPTION"),
    adoptedChildren: outgoing("ADOPTION"),
    legalParents: incoming("LEGAL_PARENT"),
    legalChildren: outgoing("LEGAL_PARENT"),
    caregivers: incoming("CARE"),
    dependents: outgoing("CARE"),
    housemates: [...incoming("COHABITATION"), ...outgoing("COHABITATION")].sort(byId),
  };
}
