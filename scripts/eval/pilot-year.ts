/** Measure only synchronous mechanisms. The replay oracle supplies no wall clock. */
import { isDeepStrictEqual } from "node:util";
import {
  createVillageYear,
  generateVillagePopulation,
  hashState,
  populationPreset,
  type VillageYear,
  type YearState,
} from "@ai-fantasy/engine";
import { profile, type Cell } from "./pilot-plan.ts";
import { must } from "./village-encounter-fixtures.ts";

type Entry = ReturnType<VillageYear["remember"]>["record"];
type Phase = keyof ReturnType<typeof charges>;
export interface Watch {
  readonly time: () => number;
  readonly guard: (state: YearState) => void;
}

const untimed: Watch = { time: () => 0, guard: () => undefined };
function charges() {
  return {
    setupMs: 0,
    calendarMs: 0,
    perceptionMs: 0,
    decisionMs: 0,
    settlementMs: 0,
    memoryMs: 0,
    sealMs: 0,
    diagnosticMs: 0,
  };
}

function collector(enabled: boolean, watch: Watch) {
  const costs = charges();
  const trace: string[] = [];
  function measure<T>(phase: Phase, operation: () => T) {
    const start = watch.time();
    const value = operation();
    costs[phase] += watch.time() - start;
    return value;
  }
  function diagnose(record: Entry) {
    if (!enabled) return;
    measure("diagnosticMs", () => {
      const { day, turns, phases, choices, purchases, evictions } = record;
      trace.push(hashState({ day, turns, phases, choices, purchases, evictions }));
    });
  }
  return { measure, diagnose, watch, costs, trace };
}

type Meter = ReturnType<typeof collector>;
function tick(cycle: VillageYear, state: YearState, meter: Meter) {
  const { measure } = meter;
  const clock = measure("calendarMs", () => must(cycle.calendar(state)));
  const panel = measure("perceptionMs", () => must(cycle.perceive(clock)));
  const chosen = measure("decisionMs", () => must(cycle.decide(clock, panel)));
  const paid = measure("settlementMs", () => must(cycle.settle(clock)));
  const next = measure("memoryMs", () => cycle.remember(clock, chosen, paid));
  meter.diagnose(next.record);
  return next;
}

function interval(cycle: VillageYear, previous: YearState, until: number, meter: Meter) {
  let state = previous;
  const journal: Entry[] = [];
  while (state.day < until) {
    const next = tick(cycle, state, meter);
    const { limits } = profile;
    if (
      next.record.events > limits.perInstant ||
      next.state.totals.operations > limits.perBatch ||
      next.record.phases.length !== limits.phases
    )
      throw new Error("censored-operations");
    meter.watch.guard(next.state);
    state = next.state;
    journal.push(next.record);
  }
  const seal = meter.measure("sealMs", () => must(cycle.seal(state)));
  return { state, seal, journal, costs: { ...meter.costs } };
}

function initialize(cell: Cell) {
  const request = populationPreset(cell.population, cell.key);
  const world = must(generateVillagePopulation(request));
  const cycle = must(createVillageYear(world, { formatVersion: 1, density: cell.density }));
  return { request, cycle };
}
type Segment = ReturnType<typeof interval>;
type Request = ReturnType<typeof populationPreset>;

function frame(request: Request, part: Segment) {
  return { day: part.state.day, state: { request, state: part.state }, journal: part.journal };
}

function proof(start: Segment["seal"], june: Segment, end: Segment) {
  const { totals, block, deaths } = end.state;
  const journal = [...june.journal, ...end.journal];
  const shock = journal[profile.crisis];
  if (!shock) throw new Error("INCOMPLETE");
  const day121 = {
    overdue: shock.overdue,
    evictions: shock.evictions,
    payments: shock.payments,
    deaths: shock.shocks.length,
  };
  const inspected = journal.reduce((n, row) => n + row.inspected, 0);
  const proposals = journal.reduce((n, row) => n + row.choices.length, 0);
  const maxPairs = Math.max(...journal.map((row) => row.pairs));
  const maxMeetings = Math.max(...journal.map((row) => row.encounters.length));
  return {
    block,
    start,
    june: june.seal,
    end: end.seal,
    ...totals,
    inspected,
    proposals,
    maxPairs,
    maxMeetings,
    day121,
    deaths: deaths.length,
    journal: hashState(journal),
  };
}

/** Recompute a complete year including the three boundary seals and no file or browser service. */
export function advancePilot(cell: Cell, diagnostic: boolean, watch: Watch = untimed) {
  const meter = collector(diagnostic, watch);
  const { cycle, request } = meter.measure("setupMs", () => initialize(cell));
  const start = meter.measure("sealMs", () => must(cycle.seal(cycle.initial)));
  const june = interval(cycle, cycle.initial, profile.branch, meter);
  const end = interval(cycle, june.state, profile.days, meter);
  const frames = [frame(request, june), frame(request, end)] as const;
  return {
    frames,
    proof: proof(start, june, end),
    decisions: meter.trace.length,
    trace: hashState(meter.trace),
    juneCosts: june.costs,
    costs: end.costs,
  };
}

export type AnnualSample = ReturnType<typeof advancePilot>;
type Snapshot = ReturnType<typeof frame>["state"];

function recover(input: unknown, expected: Snapshot): Snapshot {
  if (!sameSnapshot(input, expected)) throw new Error("BOUNDARY");
  return input;
}
function sameSnapshot(input: unknown, expected: Snapshot): input is Snapshot {
  return isDeepStrictEqual(input, expected);
}

/** Reopen a stored copy, regenerate the founding population, verify both seals and the whole suffix. */
export function replayPilot(
  sample: AnnualSample,
  restored: readonly unknown[],
  watch: Watch = untimed,
) {
  if (restored.length !== 2) throw new Error("BOUNDARY_COUNT");
  const june = recover(restored[0], sample.frames[0].state);
  const latest = recover(restored[1], sample.frames[1].state);
  const world = must(generateVillagePopulation(june.request));
  const cycle = must(createVillageYear(world, { formatVersion: 1, density: june.state.density }));
  if (!isDeepStrictEqual(must(cycle.seal(june.state)), sample.proof.june))
    throw new Error("JUNE_SEAL");
  if (!isDeepStrictEqual(must(cycle.seal(latest.state)), sample.proof.end))
    throw new Error("END_SEAL");
  const branch = interval(cycle, june.state, profile.days, collector(false, watch));
  if (
    !isDeepStrictEqual(branch.seal, sample.proof.end) ||
    !isDeepStrictEqual(branch.journal, sample.frames[1].journal)
  )
    throw new Error("REPLAY");
  return { days: branch.journal.length, hash: branch.seal.hash, costs: branch.costs };
}
