/** Freeze the facts that can affect an observer before collecting any intentions. */
import { err, ok } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import {
  cutSchema,
  type Assignment,
  type Attempt,
  type Cut,
  type Link,
  type Peer,
  type Tables,
  type VillageContactContext,
  type Work,
} from "./contact-types.ts";
import type { VillageEpisodeHistory } from "./episodes.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { ResidentId } from "./ids.ts";
import type { ScheduleAgenda } from "./schedule.ts";
import { checkVillageVisits } from "./visits-check.ts";
import { presenceIndex } from "./visits-query.ts";

function childrenOf(foundation: VillageFoundation) {
  const links = new Map<number, Set<number>>();
  for (const { parent, child } of foundation.kinship) {
    const children = links.get(parent) ?? new Set<number>();
    children.add(child);
    links.set(parent, children);
  }
  return links;
}

function knownKin(foundation: VillageFoundation, cut: Cut): Peer[] | null {
  const result: Peer[] = [];
  const links = childrenOf(foundation);
  const seen = new Map<number, Set<number>>();
  for (const { resident, contact, since } of cut.kin) {
    const family = seen.get(resident) ?? new Set<number>();
    const real = links.get(resident)?.has(contact) || links.get(contact)?.has(resident);
    if (!real || family.has(contact)) return null;
    family.add(contact);
    seen.set(resident, family);
    if (since <= cut.at) result.push({ resident, contact });
  }
  return result;
}

function distinctPeers(people: ReadonlySet<number>, link: Link) {
  return link.resident !== link.contact && people.has(link.resident) && people.has(link.contact);
}

function validAssignments(people: ReadonlySet<number>, agenda: ScheduleAgenda, cut: Cut) {
  const pending = new Map(agenda.entries.map((e) => [Number(e.eventId), e.revision]));
  const cancelled = new Map(agenda.cancelled.map((e) => [Number(e.eventId), e.revision]));
  const links = new Map<number, Assignment>();
  for (const row of cut.tasks) {
    const { eventId, revision } = row;
    if (!distinctPeers(people, row) || links.has(eventId)) return null;
    const live = pending.get(eventId);
    const removed = cancelled.get(eventId);
    if (live && removed) return null;
    if ((live ?? removed) !== revision) return null;
    links.set(eventId, row);
  }
  return links;
}

/** Preserve the authoritative order, including causal wave and phase before event id. */
function activeTasks(people: ReadonlySet<number>, agenda: ScheduleAgenda, cut: Cut): Work[] | null {
  const links = validAssignments(people, agenda, cut);
  if (!links) return null;
  const work: Work[] = [];
  for (const { eventId, instant } of agenda.entries) {
    const row = links.get(eventId);
    if (!row || row.since > cut.at) continue;
    work.push({ resident: row.resident, contact: row.contact, eventId, due: instant });
  }
  return work;
}

function addReports(
  rows: Peer[],
  view: VillageEpisodeHistory,
  id: ResidentId,
  people: ReadonlySet<number>,
) {
  const { observer, entries } = view;
  if (observer.kind !== "RESIDENT" || observer.resident !== id) return false;
  for (const entry of entries) {
    if (entry.kind !== "MEMORY" || entry.receivedAt > view.cut) return false;
    const contact = entry.reportedBy;
    if (contact !== null && contact !== id && people.has(contact))
      rows.push({ resident: id, contact });
  }
  return true;
}

function activeReports(ctx: VillageContactContext, people: ReadonlySet<number>, at: Instant) {
  const reports: Peer[] = [];
  for (const { id } of ctx.foundation.identities.residents) {
    const view = ctx.episodes.read({ observer: { kind: "RESIDENT", resident: id }, at });
    if (!view.ok || view.value.cut !== at) return null;
    if (!addReports(reports, view.value, id, people)) return null;
  }
  return reports;
}

/** Derive lists of endpoint records. No records are allocated per potential pair. */
export function contactTables(ctx: VillageContactContext, raw: unknown): Attempt<Tables> {
  const parsed = cutSchema.safeParse(raw);
  const { foundation, visits, agenda } = ctx;
  if (!parsed.success || !checkVillageVisits(foundation, visits).ok)
    return err({ code: "INVALID_CUT" });
  const cut = parsed.data;
  const at = cut.at as Instant;
  const people = new Set<number>(foundation.identities.residents.map((r) => r.id));
  const kin = knownKin(foundation, cut);
  if (!kin) return err({ code: "INVALID_KIN" });
  const tasks = activeTasks(people, agenda, cut);
  if (!tasks) return err({ code: "INVALID_TASK" });
  const reports = activeReports(ctx, people, at);
  if (!reports) return err({ code: "INVALID_VIEW" });
  const active = (r: { from: number; until: number }) => r.from <= at && at < r.until;
  const presence = presenceIndex(foundation, visits).filter(active);
  const busy = new Set<number>(visits.meetings.filter(active).flatMap((m) => m.attention));
  return ok({ at, people, presence, busy, kin, reports, tasks });
}
