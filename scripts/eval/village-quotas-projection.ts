/** Project a prototype village into the integers that the native observer publishes. */
import { createHash } from "node:crypto";
import {
  createVillageYear,
  generateVillagePopulation,
  type Founder,
  type VillagePopulation,
  type VillageYear,
  type YearState,
} from "@ai-fantasy/engine";
import { must } from "./village-encounter-fixtures.ts";
import { densityOf, itemAt, requestOf, type Recipe } from "./village-quotas-recipe.ts";

type Entry = ReturnType<VillageYear["remember"]>["record"];
interface Run {
  readonly world: VillagePopulation;
  readonly state: YearState;
  readonly journal: readonly Entry[];
  readonly next: number;
}
/** `state` follows the historical projection. `terms` holds the public fields it leaves out. */
export interface Projection {
  readonly refused: string | null;
  readonly state: readonly number[];
  readonly terms: readonly number[];
}

const NONE = 0xffffffff;
const NOBODY = 511;
const DAY = 86_400;
const CONTACTS = { WAIT: 0, REMIND: 1, APPROACH: 2 } as const;
const OCCUPATIONS = { CHILD: 0, HOUSEHOLD: 1, WORKER: 2 } as const;
const [CASH, GRAIN, FOOD, WATER] = [0, 1, 4, 5];

function live(world: VillagePopulation, recipe: Recipe): Run {
  const cycle = must(createVillageYear(world, { formatVersion: 1, density: densityOf(recipe) }));
  const days = itemAt(recipe, 4);
  const journal: Entry[] = [];
  let state = cycle.initial;
  while (state.day < days) {
    const clock = must(cycle.calendar(state));
    const chosen = must(cycle.decide(clock, must(cycle.perceive(clock))));
    const day = cycle.remember(clock, chosen, must(cycle.settle(clock)));
    state = day.state;
    journal.push(day.record);
  }
  return { world, state, journal, next: must(cycle.seal(state)).next.outcome };
}

function summary({ state, journal, next }: Run) {
  const { totals: t, people } = state;
  const inspected = journal.reduce((sum, day) => sum + day.inspected, 0);
  const social = [t.turns, t.work, t.pairs, t.encounters, t.meals];
  const costs = [t.operations, t.rejected, t.rows, t.peak, t.statements, t.maxOperations];
  return [people.length, next, ...social, ...costs, inspected];
}

function founders({ world, state }: Run) {
  const lost = new Set<number>(state.deaths.map((death) => death.resident));
  const child = new Map<number, number>(world.foundation.kinship.map((k) => [k.parent, k.child]));
  const ageOf = ({ resident }: Founder) => {
    const { bornAt } = itemAt(world.foundation.identities.residents, resident);
    if (bornAt === null) throw new Error(`founder ${resident} without a birth`);
    return Math.abs(bornAt) / DAY;
  };
  return world.people.flatMap((person) => [
    person.home,
    person.nameId,
    ageOf(person),
    person.workplace ?? NONE,
    child.get(person.resident) ?? NONE,
    OCCUPATIONS[person.occupation],
    Number(lost.has(person.resident)),
  ]);
}

function balances({ world, state }: Run) {
  const homes = world.foundation.households.length;
  const books = new Map(state.ledger.balances.map((b) => [`${b.account}:${b.resource}`, b.amount]));
  const row = (account: number, resource: number) => [
    account,
    resource,
    books.get(`${account}:${resource}`) ?? 0,
  ];
  const owners = world.foundation.ownerships.slice(homes).map((title) => homes + title.resident);
  return [
    ...world.foundation.households.flatMap((_, home) =>
      [CASH, FOOD, WATER].flatMap((resource) => row(home, resource)),
    ),
    ...owners
      .sort((a, b) => a - b)
      .flatMap((account) => [...row(account, CASH), ...row(account, GRAIN)]),
  ];
}

function counts(day: Entry) {
  const meals = day.purchases.filter((purchase) => purchase.cost > 0).length;
  const work = day.turns.filter((activity) => activity === 1).length;
  const visits = [day.present, day.pairs, day.inspected, day.rejected, day.encounters.length];
  const books = [day.purchases.length, meals, day.rows, day.overdue, day.payments];
  const crisis = [day.shocks.length, day.evictions.length];
  return [day.roll.outcome, day.turns.length, ...visits, ...books, ...crisis, day.events, work];
}

function diary(day: Entry) {
  const leads = new Set<number>(day.encounters.map(([first]) => first));
  const choices = day.choices.flatMap(({ fact }) => [
    fact.resident,
    fact.contact ?? NOBODY,
    CONTACTS[fact.kind],
    Number(leads.has(fact.resident)),
  ]);
  const purchases = day.purchases.flatMap((p) => [
    p.eventId,
    p.household,
    p.vendor,
    p.buyer,
    p.cost,
    p.score,
  ]);
  const shocks = day.shocks.map((shock) => shock.resident);
  return [
    ...counts(day),
    ...day.turns,
    ...choices,
    ...purchases,
    ...day.phases,
    ...shocks,
    day.roll.value,
  ];
}

function residents({ people }: YearState) {
  return people.flatMap((p) => [
    p.resident,
    p.work,
    p.rest,
    p.care,
    p.streak,
    p.visits,
    p.last ?? NONE,
  ]);
}

function lots({ world, state }: Run) {
  const opening = new Map<number, number>(
    world.ledger.balances.filter((b) => b.resource === CASH).map((b) => [b.account, b.amount]),
  );
  return world.foundation.households.flatMap((_, home) => {
    const debts = state.ledger.obligations.filter((debt) => debt.debtor === home);
    return [
      itemAt(world.foundation.places, home).occupancy.length,
      debts.reduce((sum, debt) => sum + debt.outstanding, 0),
      itemAt(world.foundation.ownerships, home).resident,
      opening.get(home) ?? 0,
    ];
  });
}

function parents({ foundation, people }: VillagePopulation) {
  return people.flatMap(({ resident }) => {
    const pair = foundation.kinship.filter((k) => k.child === resident).map((k) => k.parent);
    const [first, second] = pair.sort((a, b) => a - b);
    return [first ?? NONE, second ?? NONE];
  });
}

/** Run a recipe on the prototype. An unexpected failure after the founding throws. */
export function projectVillage(recipe: Recipe): Projection {
  const opening = generateVillagePopulation(requestOf(recipe));
  if (!opening.ok) return { refused: opening.error.code, state: [], terms: [] };
  const run = live(opening.value, recipe);
  const { obligations } = run.state.ledger;
  const settled = obligations.filter((debt) => debt.outstanding === 0).length;
  const journal = run.journal.flatMap(diary);
  const people = [...founders(run), ...residents(run.state)];
  return {
    refused: null,
    state: [...recipe.slice(0, 5), ...summary(run), ...people, ...balances(run), ...journal],
    terms: [...lots(run), ...parents(run.world), obligations.length, settled],
  };
}

/** SHA-256 of the words as little-endian unsigned 32-bit integers. */
export function digestOf(words: readonly number[]): string {
  const data = new DataView(new ArrayBuffer(words.length * 4));
  words.forEach((word, index) => {
    if (word !== word >>> 0) throw new Error(`word ${index} is not an unsigned integer`);
    data.setUint32(index * 4, word, true);
  });
  return createHash("sha256").update(data).digest("hex");
}
