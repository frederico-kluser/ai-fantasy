import { createVillageYear, type YearDensity } from "../../src/village/year.ts";
import { population } from "./village-population.ts";
import { value } from "./village.ts";

export function pilot(density: YearDensity = "QUIET", size = 100) {
  return value(createVillageYear(population(size, 2213), { formatVersion: 1, density }));
}

type Cycle = ReturnType<typeof pilot>;

export function days(cycle: Cycle, end: number, start = cycle.initial) {
  let state = start;
  const history = [];
  while (state.day < end) {
    const clock = value(cycle.calendar(state));
    const panel = value(cycle.perceive(clock));
    const intentions = value(cycle.decide(clock, panel));
    const paid = value(cycle.settle(clock));
    const result = cycle.remember(clock, intentions, paid);
    state = result.state;
    history.push(result.record);
  }
  return { state, history, seal: value(cycle.seal(state)) };
}
