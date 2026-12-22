/** A private folded memory and a separate complete journal of the day's inputs and outcomes. */
import { itemAt } from "../domain/lookup.ts";
import { div } from "../domain/math.ts";
import type {
  Clock,
  DailyMemory,
  Intentions,
  Settlement,
  YearTotals,
  YearState,
} from "./year-types.ts";

export const counters = (): YearTotals => ({
  turns: 0,
  work: 0,
  pairs: 0,
  encounters: 0,
  meals: 0,
  operations: 0,
  rejected: 0,
  rows: 0,
  peak: 0,
  statements: 0,
  maxOperations: 0,
});

function experience(people: readonly DailyMemory[], intents: Intentions) {
  const met = new Map<number, number>();
  for (const [a, b] of intents.encounters) {
    met.set(a, b);
    met.set(b, a);
  }
  return people.map((memory, i) => {
    const activity = itemAt(intents.turns, i);
    const peer = met.get(memory.resident);
    return {
      resident: memory.resident,
      work: memory.work + Number(activity === 1),
      rest: memory.rest + Number(activity === 0),
      care: memory.care + Number(activity === 2),
      streak: activity === 0 ? 0 : memory.streak + 1,
      visits: memory.visits + Number(peer !== undefined),
      last: peer ?? memory.last,
    };
  });
}

function journal(clock: Clock, decisions: Intentions, paid: Settlement) {
  const { day, deaths, ledger } = clock.state;
  const { roll, overdue, phases, evictions, at, count: present } = clock;
  const { choices, encounters, turns, inspected, rejected } = decisions;
  const { purchases, payments } = paid;
  const rows = paid.ledger.entries.length - ledger.entries.length;
  const pairs = div(present * Math.max(0, present - 1), 2);
  const shocks = deaths.filter((d) => d.at === at);
  const events =
    phases.length +
    turns.length +
    choices.length +
    encounters.length +
    purchases.length +
    shocks.length +
    evictions.length +
    payments;
  return {
    day: day + 1,
    at,
    phases,
    roll,
    evictions,
    shocks,
    turns,
    overdue,
    payments,
    purchases,
    present,
    pairs,
    choices,
    encounters,
    rows,
    inspected,
    rejected,
    events,
  };
}

function accumulate(previous: YearTotals, record: ReturnType<typeof journal>): YearTotals {
  const { turns, present, events, pairs, encounters, purchases, rows, rejected } = record;
  return {
    turns: previous.turns + turns.length,
    work: previous.work + turns.filter((code) => code === 1).length,
    pairs: previous.pairs + pairs,
    encounters: previous.encounters + encounters.length,
    meals: previous.meals + purchases.filter((row) => row.cost > 0).length,
    operations: previous.operations + events,
    maxOperations: Math.max(previous.maxOperations, events),
    peak: Math.max(previous.peak, present),
    rows: previous.rows + rows,
    rejected: previous.rejected + rejected,
    statements: previous.statements + purchases.length,
  };
}

/** Materialize the next immutable boundary only after all the mechanisms have succeeded. */
export function remember(clock: Clock, decisions: Intentions, paid: Settlement) {
  const record = journal(clock, decisions, paid);
  const people = experience(clock.state.people, decisions);
  const totals = accumulate(clock.state.totals, record);
  const state: YearState = {
    ...clock.state,
    day: record.day,
    ledger: paid.ledger,
    agenda: clock.agenda,
    people,
    totals,
  };
  return { state, record };
}
