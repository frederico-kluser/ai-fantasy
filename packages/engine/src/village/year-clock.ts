/** TEM-03 consumes the seven phases before this day's private decisions. */
import { err, ok } from "../domain/result.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import { drawVillage, drawAddress } from "./draws.ts";
import type { VillageFactId } from "./ids.ts";
import type { VillagePopulation } from "./population.ts";
import { emptyAgenda, scheduleEvent, SCHEDULE_PHASES, type ScheduleAgenda } from "./schedule.ts";
import { runInstant } from "./schedule-run.ts";
import { disaster } from "./year-crisis.ts";
import type { Attempt, Clock, YearState } from "./year-types.ts";

export const dawn = (day: number) => (day * SECONDS_PER_DAY) as Instant;

export function agendaFor(day: number): Attempt<ScheduleAgenda> {
  let agenda = emptyAgenda();
  for (const [i, phase] of SCHEDULE_PHASES.entries()) {
    const eventId = (30000 + day * 7 + i) as VillageFactId;
    const next = scheduleEvent(agenda, { eventId, phase, instant: dawn(day) });
    if (!next.ok) return err({ code: "INVALID_CLOCK", detail: next.error.code });
    agenda = next.value.agenda;
  }
  return ok(agenda);
}

/** The inspector can preview the next addressed draw without consuming it. */
export function rotation(world: VillagePopulation, day: number) {
  const address = drawAddress({
    domain: "DIRECT_CHOICE",
    purpose: 77,
    entity: 0,
    instant: dawn(day),
    cause: 0,
    position: 0,
  });
  return drawVillage(world.request.key, address, { kind: "UNIFORM", bound: world.people.length });
}

function busyDay(state: YearState) {
  if (state.density === "CRISIS") return state.day === 120;
  return state.density === "FAIR" && state.day % 30 === 14;
}

function turnout(state: YearState, fair: boolean) {
  if (fair) return 60;
  if (state.density === "QUIET") return 0;
  return state.day % 7 === 6 ? 8 : 0;
}

export function calendar(world: VillagePopulation, prior: YearState): Attempt<Clock> {
  if (prior.day >= 365) return err({ code: "END_OF_YEAR" });
  const at = dawn(prior.day);
  const run = runInstant(prior.agenda, at, () => []);
  const next = agendaFor(prior.day + 1);
  const draw = rotation(world, prior.day);
  if (!run.ok || !next.ok || !draw.ok) return err({ code: "INVALID_CLOCK" });
  const shock = disaster(world, prior, at);
  if (!shock.ok) return shock;
  const { state, evictions } = shock.value;
  const fair = busyDay(state);
  const overdue = state.ledger.obligations.filter(
    (o) => o.outstanding > 0 && o.deadline.due < at,
  ).length;
  return ok({
    state,
    at,
    fair,
    count: turnout(state, fair),
    roll: draw.value.receipt,
    start: draw.value.outcome,
    agenda: next.value,
    evictions,
    overdue,
    phases: run.value.processed.map((row) => row.eventId),
  });
}
