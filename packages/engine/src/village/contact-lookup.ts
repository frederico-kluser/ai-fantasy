/** Two readers of a single snapshot. The full scan is the small-world reference. */
import type { Links, Peer, Tables, Work } from "./contact-types.ts";

export type Reader = (resident: number) => Links;

function peers(rows: readonly Peer[], resident: number) {
  return rows.filter((row) => row.resident === resident).map((row) => row.contact);
}

/** Scan every list, including work held outside the immediate neighbourhood. */
export function scan(t: Tables): Reader {
  return (resident) => {
    const { presence, kin, reports, tasks, at } = t;
    const here = presence.filter((p) => p.resident === resident)[0]?.place;
    const locals = presence
      .filter((p) => p.place === here && p.resident !== resident)
      .map((p) => p.resident);
    const family = peers(kin, resident);
    const news = peers(reports, resident);
    const due: Work[] = [];
    let next: number | null = null;
    for (const item of tasks) {
      if (item.resident !== resident) continue;
      if (item.due <= at) due.push(item);
      else if (next === null) next = item.due;
    }
    const inspected = 2 * presence.length + kin.length + reports.length + tasks.length;
    return { locals, family, news, due, next, inspected };
  };
}

function append<T>(map: Map<number, T[]>, id: number, entry: T) {
  const list = map.get(id) ?? [];
  list.push(entry);
  map.set(id, list);
}

function byRecipient(rows: readonly Peer[]) {
  const labels = new Map<number, number[]>();
  for (const { resident, contact } of rows) append(labels, resident, contact);
  return labels;
}

function deadlines(tasks: readonly Work[], at: number) {
  const due = new Map<number, Work[]>();
  const next = new Map<number, number>();
  for (const item of tasks) {
    if (item.due <= at) append(due, item.resident, item);
    else if (!next.has(item.resident)) next.set(item.resident, item.due);
  }
  return { due, next };
}

/** Only one membership per current location. Never expand the place into a graph. */
export function indexed(t: Tables): Reader {
  const here = new Map<number, number>();
  const places = new Map<number, number[]>();
  for (const { resident, place } of t.presence) {
    here.set(resident, place);
    append(places, place, resident);
  }
  const kin = byRecipient(t.kin);
  const reports = byRecipient(t.reports);
  const work = deadlines(t.tasks, t.at);
  return (resident) => {
    const place = here.get(resident);
    const present = place === undefined ? [] : (places.get(place) ?? []);
    const locals = present.filter((id) => id !== resident);
    const family = kin.get(resident) ?? [];
    const news = reports.get(resident) ?? [];
    const due = work.due.get(resident) ?? [];
    const next = work.next.get(resident) ?? null;
    const inspected =
      present.length + family.length + news.length + due.length + Number(next !== null);
    return { locals, family, news, due, next, inspected };
  };
}
