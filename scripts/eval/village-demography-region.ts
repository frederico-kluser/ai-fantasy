/** The R09 region is an accounting control. A single id changes exclusive residence. */
import { advanceVillageBirths, hashState } from "@ai-fantasy/engine";
import { BIRTH, DAY, YEAR, expose, pregnancy } from "./village-demography-open.ts";
import { unwrap } from "./village-housing-support.ts";

const OPEN = 180 * DAY;
const CLOSE = OPEN + YEAR;
const TRIP = 45;
const MIGRANT = 4;
type Location = "A" | "TRANSIT" | "B";
type Event =
  | { at: number; kind: "UNION" | "DISSOLUTION"; pair: readonly [number, number] }
  | { at: number; kind: "BIRTH" | "DEATH" | "DEPARTURE" | "ARRIVAL"; id: number; trip?: number };

function events() {
  const { start } = pregnancy();
  const entry = unwrap(advanceVillageBirths(start, OPEN));
  const birth = unwrap(advanceVillageBirths(entry, BIRTH)).births[0];
  if (!birth || !entry.cases.some((row) => row.finishedAt === null)) throw new Error("No case");
  const arrival = OPEN + 130 * DAY;
  const settled = unwrap(advanceVillageBirths(entry, arrival));
  const shocks = [{ at: OPEN + 300 * DAY, fact: 710, cause: "ACCIDENT" as const }];
  const { estate, terminal } = expose(settled, MIGRANT, CLOSE, { shocks });
  if (!terminal || !estate) throw new Error("Missing terminal receipt");
  const rows: Event[] = [
    { at: OPEN + DAY, kind: "UNION", pair: [0, 1] },
    { at: birth.at, kind: "BIRTH", id: birth.resident },
    { at: arrival - DAY, kind: "DEPARTURE", id: MIGRANT, trip: TRIP },
    { at: arrival, kind: "ARRIVAL", id: MIGRANT, trip: TRIP },
    { at: OPEN + 250 * DAY, kind: "DISSOLUTION", pair: [0, 1] },
    { at: terminal.at, kind: "DEATH", id: terminal.resident },
  ];
  const a = entry.life.residents.map(({ resident }) => resident);
  return { rows, a, estate };
}

function initial(a: readonly number[]) {
  const people = new Map<number, Location>();
  for (const resident of a) people.set(resident, "A");
  for (const resident of [100, 101, 102, 103, 104]) people.set(resident, "B");
  return {
    people,
    unions: new Set<string>(),
    trips: new Map<number, number>(),
    gross: { departures: 0, arrivals: 0, births: 0, deaths: 0 },
  };
}
type Book = ReturnType<typeof initial>;

function transfer(book: Book, id: number, trip: number, leaving: boolean) {
  const { people, gross, trips } = book;
  if (leaving) {
    if (people.get(id) !== "A" || trips.has(trip)) throw new Error("Invalid origin");
    trips.set(trip, id);
    people.set(id, "TRANSIT");
    gross.departures += 1;
    return;
  }
  if (people.get(id) !== "TRANSIT" || trips.get(trip) !== id) throw new Error("Invalid trip");
  trips.delete(trip);
  people.set(id, "B");
  gross.arrivals += 1;
}

function pairEvent(book: Book, row: Extract<Event, { pair: readonly number[] }>) {
  const key = row.pair.join("-");
  if (!row.pair.every((id) => book.people.get(id) === "A")) throw new Error("Missing partner");
  if (row.kind === "UNION") book.unions.add(key);
  else if (!book.unions.delete(key)) throw new Error("Missing union");
}

function apply(book: Book, row: Event) {
  const { people, gross } = book;
  if ("pair" in row) {
    pairEvent(book, row);
    return;
  }
  if (row.kind === "DEATH") {
    if (people.get(row.id) !== "B") throw new Error("Wrong estate");
    people.delete(row.id);
    gross.deaths += 1;
  } else if (row.kind === "BIRTH") {
    if (people.has(row.id)) throw new Error("Duplicate birth");
    people.set(row.id, "A");
    gross.births += 1;
  } else {
    if (row.trip === undefined) throw new Error("Missing trip");
    transfer(book, row.id, row.trip, row.kind === "DEPARTURE");
  }
}

function check(book: Book) {
  const { people, trips, gross } = book;
  const rows = [...people.values()];
  const a = rows.filter((where) => where === "A").length;
  const b = rows.filter((where) => where === "B").length;
  const accounted =
    a === 8 + gross.births - gross.departures && b === 5 + gross.arrivals - gross.deaths;
  if (!accounted || people.size !== a + b + trips.size) throw new Error("Missing resident");
  return { population: [a, b], union: book.unions.size, inTransit: trips.size };
}

function run(input: ReturnType<typeof events>, parts: number) {
  const book = initial(input.a);
  const cuts = [];
  const transit = [];
  for (let part = 1; part <= parts; part += 1) {
    const from = OPEN + ((part - 1) * YEAR) / parts;
    const to = OPEN + (part * YEAR) / parts;
    for (const row of input.rows.filter((item) => from < item.at && item.at <= to)) {
      apply(book, row);
      transit.push(check(book).inTransit);
    }
    cuts.push({ at: to, ...check(book), gross: { ...book.gross } });
  }
  const closing = cuts.at(-1);
  const middle = cuts[parts / 2 - 1];
  if (!middle || !closing) throw new Error("Incomplete region");
  const digest = hashState({ people: [...book.people], middle, closing, transit });
  return { digest, middle, closing, transit, cuts };
}

function secondArrival(input: ReturnType<typeof events>) {
  const book = initial(input.a);
  for (const row of input.rows) {
    apply(book, row);
    if (row.kind !== "ARRIVAL") continue;
    try {
      apply(book, row);
    } catch (error) {
      return error instanceof Error ? error.message : "Unexpected error";
    }
  }
  return null;
}

/** Compare the two common cutoffs and the full trajectory, including the transit account. */
export function compareRegion() {
  const input = events();
  const half = run(input, 2);
  const monthly = run(input, 12);
  return {
    duplicate: secondArrival(input),
    middle: half.middle.population,
    closing: half.closing.population,
    gross: half.closing.gross,
    union: [half.middle.union, half.closing.union],
    uniqueInTransit: half.transit.join() === "0,0,1,0,0,0",
    inventory: input.estate.resident === MIGRANT,
    divergence: half.digest === monthly.digest ? null : "regional",
    half,
    monthly,
    events: input.rows,
  };
}
