/** Independent second grid and TEM-03 agenda for the directed month (E1). */
import {
  SECONDS_PER_DAY,
  emptyAgenda,
  nextEntry,
  runInstant,
  scheduleEvent,
  type SchedulePhase,
  type ScheduleRequest,
} from "@ai-fantasy/engine";
import { factOf, instantOf, must } from "./village-encounter-fixtures.ts";

/** Last second of day 15, after settlement and before arrears are assessed. */
export const DUE = 15 * SECONDS_PER_DAY - 1;
/** Exclusive upper bound of the thirty-day run. */
export const MONTH_END = 30 * SECONDS_PER_DAY;
/** Agreed start on day 16 at 10:30. */
export const MEETING = DUE + 1 + 37_800;
/** Independent per-second control and the engine event scheduler. */
export type MonthClock = "grid" | "queue";
/** Finite case interventions and daily resolutions. */
export type MonthAction =
  `DAY_${number}` | "ASSESS" | "RETRY" | "ARRANGE" | "MEET" | "ENCOUNTER" | "END";

interface Event extends ScheduleRequest {
  readonly action: MonthAction;
}

/** The entire batch must commit before exposing its new agenda. */
export interface MonthBatch {
  readonly at: number;
  readonly events: readonly Pick<Event, "eventId" | "phase" | "action">[];
  readonly actions: readonly MonthAction[];
  readonly pending: readonly MonthAction[];
}

function event(id: number, time: number, phase: SchedulePhase, action: MonthAction): Event {
  return { eventId: factOf(id), instant: instantOf(time), phase, action };
}

function inputs(reverse: boolean): Event[] {
  const rows: Event[] = [];
  for (let day = 0; day < 30; day++) {
    const time = day === 14 ? DUE : Math.max(2, day * SECONDS_PER_DAY);
    rows.push(event(6000 + day, time, "SETTLE_TRANSFERS", `DAY_${day}`));
  }
  rows.push(event(2800, DUE, "ASSESS_OVERDUE", "ASSESS"));
  rows.push(event(2801, DUE + 1, "ASSESS_OVERDUE", "RETRY"));
  rows.push(event(2802, MEETING, "COLLECT_INTENTS", "MEET"));
  rows.push(event(2804, 14 * SECONDS_PER_DAY, "COLLECT_INTENTS", "ARRANGE"));
  rows.push(event(2805, MEETING + 30, "CLOSE_INTERVALS", "ENCOUNTER"));
  rows.push(event(2803, MONTH_END, "CLOSE_INTERVALS", "END"));
  return reverse ? rows.reverse() : rows;
}

function queue(rows: Event[]): MonthBatch[] {
  const actions = new Map(rows.map((row) => [row.eventId, row.action]));
  function actionOf(row: Pick<Event, "eventId">): MonthAction {
    const action = actions.get(row.eventId);
    if (!action) throw new Error("missing event in the month");
    return action;
  }
  let agenda = emptyAgenda();
  for (const { eventId, instant, phase } of rows) {
    agenda = must(scheduleEvent(agenda, { eventId, instant, phase })).agenda;
  }
  const result: MonthBatch[] = [];
  for (let next = nextEntry(agenda); next !== null; next = nextEntry(agenda)) {
    const { instant: at } = next;
    const batch = must(runInstant(agenda, at, () => []));
    agenda = batch.agenda;
    result.push({
      at,
      events: batch.processed.map((row) => ({
        eventId: row.eventId,
        phase: row.phase,
        action: actionOf(row),
      })),
      actions: batch.processed.map(actionOf),
      pending: agenda.entries.map(actionOf),
    });
  }
  return result;
}

function grid(rows: Event[]): MonthBatch[] {
  // Deliberately independent of the queue's sorting function and phase table.
  const phases = ["CLOSE_INTERVALS", "SETTLE_TRANSFERS", "ASSESS_OVERDUE", "COLLECT_INTENTS"];
  const cells = Map.groupBy(rows, (row) => row.instant as number);
  const reached: Omit<MonthBatch, "pending">[] = [];
  for (let at = 0; at <= MONTH_END; at++) {
    const cell = cells.get(at);
    if (!cell) continue;
    const events = phases.flatMap((phase) =>
      cell
        .filter((row) => row.phase === phase)
        .map(({ eventId, phase: kind, action }) => ({ eventId, phase: kind, action })),
    );
    reached.push({ at, events, actions: events.map((row) => row.action) });
  }
  return reached.map((batch, i) => ({
    ...batch,
    pending: reached.slice(i + 1).flatMap((item) => item.actions),
  }));
}

/** Dispatch real transfer and debt batches, never using insertion position as a tie key. */
export function monthTimeline(mode: MonthClock, reverse: boolean): MonthBatch[] {
  const events = inputs(reverse);
  return mode === "grid" ? grid(events) : queue(events);
}
