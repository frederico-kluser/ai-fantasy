/** A single annual development workload for VIL-03. No timer or diagnostic enters these rules. */
import { err, ok } from "../domain/result.ts";
import { hashState } from "../session/hash.ts";
import type { DrawReceipt } from "./draws.ts";
import { ledgerReport } from "./ledger.ts";
import {
  measureVillagePopulation,
  type PopulationCensus,
  type VillagePopulation,
} from "./population.ts";
import { fund, settle } from "./year-books.ts";
import { agendaFor, calendar, dawn, rotation } from "./year-clock.ts";
import { remember, counters } from "./year-memory.ts";
import {
  pilotProfile,
  type Attempt,
  type Clock,
  type Panel,
  type YearState,
} from "./year-types.ts";
import { decide, perceive } from "./year-visits.ts";

export type { YearDensity, YearState } from "./year-types.ts";

interface Boundary {
  readonly hash: string;
  readonly agenda: string;
  readonly next: DrawReceipt;
  readonly census: PopulationCensus;
}

function seal(world: VillagePopulation, state: YearState): Attempt<Boundary> {
  const events = state.deaths.map(({ fact, resident, at }) => ({
    fact,
    resident,
    at,
    kind: "DEATH",
  }));
  const cut = { formatVersion: 1, until: dawn(state.day), events };
  const census = measureVillagePopulation(world, cut);
  if (!census.ok || census.value.residents.personDays !== state.totals.turns)
    return err({ code: "INVALID_CENSUS" } as const);
  const next = rotation(world, state.day);
  if (!next.ok) return err({ code: "INVALID_CLOCK" } as const);
  if (!ledgerReport(state.ledger).closes) return err({ code: "INVALID_BOOKS" } as const);
  return ok({
    hash: hashState(state),
    agenda: hashState(state.agenda),
    next: next.value.receipt,
    census: census.value,
  });
}

function bind(world: VillagePopulation, initial: YearState) {
  return {
    initial,
    calendar: (state: YearState) => calendar(world, state),
    perceive: (clock: Clock) => perceive(world, clock),
    decide: (clock: Clock, panel: Panel) => decide(world, clock, panel),
    settle: (clock: Clock) => settle(world, clock),
    remember,
    seal: (state: YearState) => seal(world, state),
  };
}

/** Coordinator-only phases. Each method takes values returned by the same verified opening. */
export type VillageYear = ReturnType<typeof bind>;

/**
 * Open the workload on a validated VIL-01 population. The time steps are integer days.
 * Only a successful closing step publishes a boundary. Neither reads nor timings cause events.
 */
export function createVillageYear(world: VillagePopulation, raw: unknown): Attempt<VillageYear> {
  const parsed = pilotProfile.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_YEAR" });
  const { density } = parsed.data;
  const ledger = fund(world, density);
  if (!ledger.ok) return ledger;
  const agenda = agendaFor(0);
  if (!agenda.ok) return agenda;
  const people = world.people.map(({ resident }) => ({
    resident,
    work: 0,
    rest: 0,
    care: 0,
    streak: 0,
    visits: 0,
    last: null,
  }));
  const { block, housing, archive } = world;
  return ok(
    bind(world, {
      formatVersion: 1,
      block,
      density,
      day: 0,
      people,
      ledger: ledger.value,
      archive,
      housing,
      agenda: agenda.value,
      estates: [],
      deaths: [],
      totals: counters(),
    }),
  );
}
