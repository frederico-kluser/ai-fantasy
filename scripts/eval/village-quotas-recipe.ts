/** Village recipes as the 24 words of the native plan. A zero household count selects a preset. */
import { populationPreset, type YearDensity } from "@ai-fantasy/engine";

export type Recipe = readonly number[];
export const RECIPE_WORDS = 24;
const DENSITIES: readonly YearDensity[] = ["QUIET", "ROUTINE", "FAIR", "CRISIS"];
const PRESET = Array<number>(RECIPE_WORDS - 5).fill(0);
const YEAR = 365;
/** Cuts around the opening, the monthly fair, the due date and the end of the year. */
const CUTS = [0, 1, 2, 15, 30, 119, 120, 121, 122, 181, 364, YEAR];
const MAX = 1_000_000;

/** An indexed read that throws instead of spreading `undefined`. */
export function itemAt<T>(values: readonly T[], index: number): T {
  const value = values[index];
  if (value === undefined) throw new RangeError(`missing item ${index}`);
  return value;
}

export function densityOf(recipe: Recipe): YearDensity {
  return itemAt(DENSITIES, itemAt(recipe, 1));
}

/** Untyped on purpose. The prototype has to judge quotas that its own type forbids. */
export function requestOf(recipe: Recipe): unknown {
  const word = (index: number) => itemAt(recipe, index);
  const key = { low: word(2), high: word(3) };
  if (word(5) === 0) return populationPreset(word(0), key);
  return {
    formatVersion: 1,
    population: word(0),
    key,
    households: word(5),
    children: word(6),
    parentsPerChild: word(7),
    homeCapacity: word(8),
    adultAge: { min: word(9), max: word(10) },
    childAge: { min: word(11), max: word(12) },
    workers: word(13),
    workshops: word(14),
    placesPerWorkshop: word(15),
    nameCount: word(16),
    resources: {
      cashPerHome: word(17),
      cashSpread: word(18),
      foodPerPerson: word(19),
      waterPerPerson: word(20),
      cashPerWorkshop: word(21),
      grainPerWorkshop: word(22),
      costPerHome: word(23),
    },
  };
}

/** SplitMix32. The draws choose test inputs and never enter a simulation. */
function source(seed: number, index: number) {
  let state = (Math.imul(seed, 1_000_003) + index) >>> 0;
  const next = () => {
    state = (state + 0x9e3779b9) >>> 0;
    let z = state;
    z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0;
    z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0;
    return (z ^ (z >>> 16)) >>> 0;
  };
  const range = (low: number, high: number) => low + (next() % (high - low + 1));
  const pick = (options: readonly number[]) => itemAt(options, next() % options.length);
  return { next, range, pick };
}
type Source = ReturnType<typeof source>;

function homes({ pick, range }: Source, population: number, density: number) {
  // Fewer homes stay outside the native domain. Lenders are homes 5 to 9 in a crisis.
  const least = density === 3 ? 10 : 6;
  const parents = pick([1, 2]);
  const households = pick([least, range(least, 40), range(least, population), population]);
  const most = Math.min(households, Math.floor((population - households) / parents));
  const children = pick([0, most, range(0, most)]);
  const seats = Math.max(Math.ceil(population / households), children > 0 ? parents + 1 : 1);
  return [households, children, parents, Math.min(300, seats + pick([0, 0, 1, 5]))] as const;
}

function ages({ range }: Source, children: number) {
  const childMin = range(1, 17);
  const childMax = range(childMin, 17);
  const adultMin = range(18, 64);
  const adultMax = range(Math.max(adultMin, children > 0 ? childMax + 18 : 18), 64);
  return [adultMin, adultMax, childMin, childMax];
}

function jobs({ pick, range }: Source, adults: number) {
  const workers = pick([1, adults, range(1, adults)]);
  const workshops = pick([1, Math.min(workers, 12), range(1, workers)]);
  const places = Math.ceil(workers / workshops) + pick([0, 0, 3]);
  return [workers, workshops, Math.min(300, places)];
}

/** Four is the opening loan, so low balances exercise lenders and debtors without cash. */
function resources({ pick }: Source) {
  const cash = pick([1, 2, 3, 4, 5, 6, 8, 12, 20, 80, MAX]);
  const spread = pick([0, 0, Math.min(cash - 1, 1), Math.min(cash - 1, 10), cash - 1]);
  const [food, water] = [pick([1, 1, 2, 3, 30, MAX]), pick([1, 45, MAX])];
  return [cash, spread, food, water, pick([1, 900, MAX]), pick([1, 300, MAX]), pick([1, 600, MAX])];
}

/** Every fourth draw keeps a preset. The others have explicit and feasible quotas. */
export function drawRecipe(seed: number, index: number): Recipe {
  const draws = source(seed, index);
  const { next, range, pick } = draws;
  const density = range(0, 3);
  const population = pick([100, 101, 299, 300, range(100, 300), range(100, 300)]);
  const days = pick([...CUTS, range(0, YEAR)]);
  const opening = [population, density, next(), next(), days];
  if (index % 4 === 0) return [...opening, ...PRESET];
  const home = homes(draws, population, density);
  const children = home[1];
  const people = [...ages(draws, children), ...jobs(draws, population - children), range(1, 16)];
  return [...opening, ...home, ...people, ...resources(draws)];
}
