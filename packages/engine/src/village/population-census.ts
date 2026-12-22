/** Read-only exposure from a complete prefix of population-changing receipts, VIL-01. */
import { z } from "zod";
import { div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import type {
  PopulationCensus,
  PopulationError,
  PopulationExposure,
  VillagePopulation,
} from "./population-types.ts";

const id = z.int().min(0);
const flow = z.strictObject({
  fact: id,
  at: id,
  resident: id,
  kind: z.enum(["BIRTH", "DEATH", "ENTRY", "EXIT", "TRAVEL", "RETURN", "VISIT", "END_VISIT"]),
});
const census = z.strictObject({ formatVersion: z.literal(1), until: id, events: z.array(flow) });
type Flow = z.infer<typeof flow>;
type Mode = "PRESENT" | "TRANSIT" | "VISITOR" | "OUTSIDE" | "DEAD";

interface Counter {
  count: number;
  peak: number;
  personSeconds: number;
}

function counter(count: number): Counter {
  return { count, peak: count, personSeconds: 0 };
}

function start(world: VillagePopulation) {
  const people = new Map<number, Mode>();
  for (const { resident } of world.people) people.set(resident, "PRESENT");
  return {
    people,
    at: 0,
    facts: new Set<number>(),
    first: world.foundation.identities.nextFact,
    gross: { births: 0, deaths: 0, entries: 0, exits: 0 },
    residents: counter(people.size),
    present: counter(people.size),
    transit: counter(0),
    visitors: counter(0),
  };
}

type Census = ReturnType<typeof start>;

function status(state: Census, mode: Mode | undefined, delta: number) {
  if (mode === "PRESENT") state.present.count += delta;
  if (mode === "TRANSIT") state.transit.count += delta;
  if (mode === "VISITOR") state.visitors.count += delta;
  if (mode === "TRANSIT" || mode === "PRESENT") state.residents.count += delta;
}

// Only a first birth can introduce a new person from within the locality.
const transitions: Record<Flow["kind"], Partial<Record<Mode | "NEW", Mode>>> = {
  BIRTH: { NEW: "PRESENT" },
  DEATH: { PRESENT: "DEAD", TRANSIT: "DEAD" },
  ENTRY: { NEW: "PRESENT", OUTSIDE: "PRESENT" },
  EXIT: { PRESENT: "OUTSIDE", TRANSIT: "OUTSIDE" },
  TRAVEL: { PRESENT: "TRANSIT" },
  RETURN: { TRANSIT: "PRESENT" },
  VISIT: { NEW: "VISITOR", OUTSIDE: "VISITOR" },
  END_VISIT: { VISITOR: "OUTSIDE" },
};

function record(state: Census, event: Flow): PopulationError | null {
  const { fact, resident, kind } = event;
  if (fact < state.first || state.facts.has(fact)) return { code: "DUPLICATE_FACT", fact };
  const prior = state.people.get(resident);
  const next = transitions[kind][prior ?? "NEW"];
  if (next === undefined) return { code: "INVALID_FLOW", fact, resident };
  status(state, prior, -1);
  status(state, next, 1);
  state.people.set(resident, next);
  state.facts.add(fact);
  if (kind === "BIRTH") state.gross.births += 1;
  if (kind === "DEATH") state.gross.deaths += 1;
  if (kind === "ENTRY") state.gross.entries += 1;
  if (kind === "EXIT") state.gross.exits += 1;
  return null;
}

// Close each complete instant as a unit. Within-instant order must never inflate a peak.
function close(state: Census, until: number): boolean {
  const elapsed = until - state.at;
  for (const row of [state.residents, state.present, state.transit, state.visitors]) {
    row.personSeconds += row.count * elapsed;
    if (!Number.isSafeInteger(row.personSeconds)) return false;
    row.peak = Math.max(row.peak, row.count);
  }
  state.at = until;
  return true;
}

function exposure(row: Counter): PopulationExposure {
  return {
    ...row,
    personDays: div(row.personSeconds, SECONDS_PER_DAY),
    remainderSeconds: row.personSeconds % SECONDS_PER_DAY,
  };
}

/** Accumulate [0, until) and report the state after all facts at until, without mutating the world. */
export function measureVillagePopulation(
  world: VillagePopulation,
  raw: unknown,
): Result<PopulationCensus, PopulationError> {
  const document = census.safeParse(raw);
  if (!document.success) return err({ code: "INVALID_CENSUS" });
  const { events, until } = document.data;
  const state = start(world);
  for (const event of events.sort((a, b) => a.at - b.at || a.fact - b.fact)) {
    if (event.at > until) return err({ code: "OUTSIDE_WINDOW", fact: event.fact });
    if (state.at !== event.at && !close(state, event.at)) return err({ code: "EXPOSURE_OVERFLOW" });
    const problem = record(state, event);
    if (problem !== null) return err(problem);
  }
  if (!close(state, until)) return err({ code: "EXPOSURE_OVERFLOW" });
  return ok({
    block: world.block,
    until,
    ...state.gross,
    residents: exposure(state.residents),
    present: exposure(state.present),
    transit: exposure(state.transit),
    visitors: exposure(state.visitors),
  });
}
