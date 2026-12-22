/** Candidate discovery for a private decision, at a closed village instant (ADR 0074). */
import { compareIds } from "../domain/ids.ts";
import { itemAt } from "../domain/lookup.ts";
import { err, ok } from "../domain/result.ts";
import { contactTables } from "./contact-frame.ts";
import { indexed, scan, type Reader } from "./contact-lookup.ts";
import {
  querySchema,
  type Attempt,
  type ContactDecision,
  type ContactOption,
  type Links,
  type Query,
  type Tables,
  type VillageContactContext,
  type VillageContactIndex,
} from "./contact-types.ts";
import { drawAddress, drawVillage } from "./draws.ts";
import type { Instant } from "./calendar.ts";

export type {
  ContactDecision,
  ContactError,
  ContactOption,
  ContactPlan,
  VillageContactContext,
  VillageContactIndex,
} from "./contact-types.ts";

interface Signals {
  contact: number;
  present: boolean;
  family: boolean;
  news: number;
  work: number[];
}

function collect(rows: Links) {
  const choices = new Map<number, Signals>();
  const candidate = (contact: number) => {
    const prior = choices.get(contact);
    if (prior) return prior;
    const created: Signals = { contact, present: false, family: false, news: 0, work: [] };
    choices.set(contact, created);
    return created;
  };
  for (const id of rows.locals) candidate(id).present = true;
  for (const id of rows.family) candidate(id).family = true;
  for (const id of rows.news) candidate(id).news += 1;
  for (const job of rows.due) candidate(job.contact).work.push(job.eventId);
  return [...choices.values()].sort((a, b) => compareIds(a.contact, b.contact));
}

function refusal(row: Signals, busy: boolean) {
  if (busy) return "OCCUPIED";
  if (!row.present && row.work.length === 0) return "AWAY";
  return null;
}

function option(row: Signals, busy: boolean): ContactOption {
  const reason = refusal(row, busy);
  const score =
    1 +
    Number(row.present) +
    2 * Number(row.family) +
    Number(row.news > 0) +
    4 * Number(row.work.length > 0);
  return { ...row, reason, weight: reason === null ? score : 0 };
}

function decide(at: Instant, query: Query, rows: Links, busy: boolean): Attempt<ContactDecision> {
  const { resident, key, cause } = query;
  const wait: ContactOption = {
    contact: null,
    present: false,
    family: false,
    news: 0,
    work: [],
    reason: null,
    weight: 1,
  };
  const options = [wait, ...collect(rows).map((row) => option(row, busy))];
  const address = drawAddress({
    domain: "DIRECT_CHOICE",
    purpose: 74,
    entity: resident,
    instant: at,
    cause,
    position: 0,
  });
  const roll = drawVillage(key, address, {
    kind: "WEIGHTED",
    weights: options.map((o) => o.weight),
  });
  if (!roll.ok) return err({ code: "INVALID_DRAW" });
  const { contact, work } = itemAt(options, roll.value.outcome);
  const kind = contact === null ? "WAIT" : work.length > 0 ? "REMIND" : "APPROACH";
  return ok({
    at,
    next: rows.next,
    options,
    draw: roll.value.receipt,
    fact: { resident, contact, kind },
  });
}

function open(t: Tables, read: Reader): VillageContactIndex {
  const { people, at, busy } = t;
  const counts = {
    residents: people.size,
    presences: t.presence.length,
    family: t.kin.length,
    news: t.reports.length,
    tasks: t.tasks.length,
  };
  return {
    counts,
    choose(raw) {
      const q = querySchema.safeParse(raw);
      if (!q.success || !people.has(q.data.resident)) return err({ code: "INVALID_OBSERVER" });
      const rows = read(q.data.resident);
      const result = decide(at, q.data, rows, busy.has(q.data.resident));
      if (!result.ok) return result;
      return ok({ decision: result.value, inspected: rows.inspected });
    },
  };
}

/**
 * Build sparse place, personal kinship, named report and deadline lists.
 * Only the coordinator sees lookup costs and draws. Choices alone never enact a visit.
 */
export function indexVillageContacts(
  ctx: VillageContactContext,
  raw: unknown,
): Attempt<VillageContactIndex> {
  const frame = contactTables(ctx, raw);
  return frame.ok ? ok(open(frame.value, indexed(frame.value))) : frame;
}

/** Exhaustive alternative to the sparse reader, for comparison and recovery. */
export function scanVillageContacts(
  ctx: VillageContactContext,
  raw: unknown,
): Attempt<VillageContactIndex> {
  const frame = contactTables(ctx, raw);
  return frame.ok ? ok(open(frame.value, scan(frame.value))) : frame;
}
