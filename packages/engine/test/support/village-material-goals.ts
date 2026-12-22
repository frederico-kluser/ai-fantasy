/** Actual archive receipts, value histories and closed daily budgets for PSI-06. */
import type { ArchiveField, ArchiveSubject, VillageArchive } from "../../src/village/archive.ts";
import { formVillageTraits } from "../../src/village/formation.ts";
import { allocateVillageDay, type RoutineDayOutcome } from "../../src/village/routines.ts";
import { createVillageLedger } from "../../src/village/ledger.ts";
import { ledgerOpening, reserveOrder, runLedgerOk } from "./village-ledgers.ts";
import { instant, value } from "./village.ts";
import {
  factInput,
  factNewsSource,
  field,
  newsInput,
  recordFactOk,
  recordNewsOk,
  residentReader,
} from "./village-archive.ts";
import { placeId, residentId } from "./village-foundation.ts";
import { routineContext, routineDay, WORK } from "./village-routines.ts";
import { upbringing } from "./village-traits.ts";
import { experience, history, type Observation } from "./village-values.ts";
import { moveRequest, planMoveOk, planStays, stayRequest } from "./village-visits.ts";

export const DAY = 86400;
interface MaterialRow {
  flag: number;
  place?: number;
  person?: number;
  at?: number;
  recipient?: number;
  amount?: number;
  value?: number;
  count?: number;
  term?: number;
  features?: MaterialRow;
}

export const RENT = { flag: 610, place: 0, amount: 10000, value: 0, term: 0, count: 1000 };
export const BUY = {
  flag: 632,
  place: 0,
  amount: 15,
  value: 300,
  count: 0,
  features: { ...RENT, flag: 622 },
};
export const QUIET = {
  flag: 630,
  place: 1,
  amount: 5,
  value: 1800,
  count: 0,
  features: { ...RENT, flag: 620, place: 1, value: 10000 },
};
export const SHARE = {
  flag: 631,
  place: 1,
  amount: 2,
  value: 300,
  count: 0,
  features: { ...RENT, flag: 621, place: 1, term: 10000 },
};
export const LEAVE = { flag: 633, place: 0, amount: 0, value: 300, count: 0 };
export const LOST = { flag: 643, term: 7, value: 0 };
export const RING = { flag: 634, term: 7, amount: 2, value: 60, count: 0 };
export const PEER = { flag: 642, person: 2, value: 9000 };
export const CREDIT = { flag: 645, amount: 10, count: 0, term: DAY + 8000 };
export const FEAR = { flag: 641, place: 0, value: 7000 };

function observedSubject(row: MaterialRow): ArchiveSubject {
  if (row.person !== undefined) return { kind: "RESIDENT", resident: residentId(row.person) };
  if (row.place !== undefined) return { kind: "PLACE", place: placeId(row.place) };
  return { kind: "SELF" };
}

function add(archive: VillageArchive, row: MaterialRow, at: number) {
  const recipient = row.recipient ?? 0;
  const visible = {
    subject: observedSubject(row),
    readers: [residentReader(recipient)],
    visibleAt: at,
  };
  const fields: ArchiveField[] = [field({ ...visible, attribute: "FLAG", value: row.flag })];
  for (const key of ["amount", "value", "count", "term"] as const) {
    const actual = row[key];
    if (actual !== undefined)
      fields.push(
        field({
          ...visible,
          attribute: key.toUpperCase() as ArchiveField["attribute"],
          value: actual,
        }),
      );
  }
  const fact = recordFactOk(archive, factInput({ occurredAt: at, fields }));
  const source = factNewsSource(fact.fact.id, "DIRECT", at);
  return recordNewsOk(fact.archive, newsInput({ source, recipient, receivedAt: at })).archive;
}

export function closedDay(previous?: RoutineDayOutcome) {
  const base = routineContext();
  const context = previous ? { ...base, ...previous } : base;
  const day = previous ? previous.day + 1 : 0;
  return value(allocateVillageDay(context, { ...routineDay(), day }));
}

export function wealthyNeighbor() {
  const initial = routineContext();
  const opening = ledgerOpening();
  const balances = opening.balances.map((row) =>
    row.account === 1 && row.resource === 0 ? { ...row, amount: 1_000_000 } : row,
  );
  const ledger = value(createVillageLedger(initial.foundation, { ...opening, balances }));
  return value(allocateVillageDay({ ...initial, ledger }, routineDay()));
}

export function reserved() {
  const initial = routineContext();
  const { ledger } = runLedgerOk(initial.ledger, 0, [reserveOrder(46, 0, 0, 18)]);
  return value(allocateVillageDay({ ...initial, ledger }, routineDay()));
}

export function earned() {
  const deferred = { ...WORK, payment: { ...WORK.payment, at: DAY } };
  return value(allocateVillageDay(routineContext(), routineDay(deferred)));
}

export function booked() {
  const base = routineContext();
  const origin = stayRequest(79, 0, 0, "VISIT", [DAY + 29000, DAY + 30000]);
  const stay = stayRequest(81, 0, 4, "VISIT", [DAY + 40000, DAY + 50000]);
  const visits = planMoveOk(
    base.foundation,
    planStays(base.foundation, [origin, stay]),
    moveRequest(80, 0, [0, 4], DAY + 30000, 10000),
  );
  return value(allocateVillageDay({ ...base, visits }, routineDay()));
}

export function idealHistory(id: number) {
  return Array.from({ length: 8 }, () => experience("IDENTITY", 10000, { kind: "IDEAL", id }));
}

/** Only the recipient's aliases appear in the private request. */
export function material(rows: MaterialRow[], personal: Observation[] = [], routine = closedDay()) {
  const entries = history(personal);
  const seed = upbringing([], 4 * DAY);
  const formation = value(formVillageTraits(seed.context, seed.document));
  let archive = entries.context.archive;
  let alias = personal.length;
  const signals = [];
  const offers = [];
  for (const [index, row] of rows.entries()) {
    const at = row.at ?? 1000 + index;
    archive = add(archive, row, at);
    if (row.recipient) continue;
    alias++;
    if (row.flag < 630 || row.flag >= 640) {
      signals.push({ at, alias });
      continue;
    }
    offers.push({ at, alias, features: row.features ? alias + 1 : null });
    if (row.features) {
      archive = add(archive, row.features, at);
      alias++;
    }
  }
  return {
    context: { archive, formation, routine, foundation: routineContext().foundation },
    request: { formatVersion: 1, resident: 0, values: entries.document, signals, offers },
    at: instant((routine.day + 1) * DAY),
  };
}
