/** Reproducible VIL-01 openings and an independent check of the census per identity. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  advanceVillageBirths,
  canEnterPlace,
  createVillageBirths,
  generateVillagePopulation,
  hashState,
  measureVillagePopulation,
  parseVillagePopulation,
  parseVillageVisits,
  populationPreset,
  populationView,
  type Founder,
  type VillagePopulation,
} from "@ai-fantasy/engine";
import { z } from "zod";
import { must } from "./village-encounter-fixtures.ts";

function readDocument(name: string): unknown {
  const file = new URL(`../../eval/village/population/${name}.json`, import.meta.url);
  return JSON.parse(readFileSync(file, "utf8"));
}

const partitions = z.array(
  z.strictObject({
    block: z.string().regex(/^[0-9a-f]{16}$/),
    part: z.enum(["PILOT", "ADJUSTMENT", "RESERVE"]),
  }),
);

/** Repeated observations and descendants of one foundation must remain in one partition. */
export function checkPopulationPartitions(raw: unknown): boolean {
  const result = partitions.safeParse(raw);
  if (!result.success) return false;
  const seen = new Map<string, string>();
  for (const { block, part } of result.data) {
    if (seen.has(block) && seen.get(block) !== part) return false;
    seen.set(block, part);
  }
  return true;
}

function opening(population: number, low: number) {
  const raw = readDocument(`founders-${population}`);
  assert.deepEqual(raw, populationPreset(population, { low, high: 70 }));
  const world = must(generateVillagePopulation(raw));
  const restored = must(parseVillagePopulation(JSON.parse(JSON.stringify(world))));
  assert.deepEqual(restored, world);
  return restored;
}

function squareMeeting(world: VillagePopulation) {
  const attention = world.people.map(({ resident }) => resident);
  const range = { place: world.square, from: 1, until: 11 };
  const first = world.foundation.identities.nextFact;
  const stays = attention.map((resident, i) => ({
    ...range,
    resident,
    eventId: first + i,
    activity: "LEISURE",
  }));
  const meeting = { ...range, eventId: first + stays.length, attention };
  const visits = must(
    parseVillageVisits({ ...world.visits, stays, meetings: [meeting] }, world.foundation),
  );
  const [record] = visits.meetings;
  assert.deepEqual(record?.attention, attention);
  return attention.length;
}

function verifyPerson(world: VillagePopulation, p: Founder) {
  const { resident, home, household, workplace } = p;
  const { foundation, life } = world;
  assert.equal(foundation.residences[resident]?.household, household);
  assert.equal(foundation.households[household]?.home, home);
  assert.equal(life.residents[resident]?.resident, resident);
  assert.ok(canEnterPlace(foundation, resident, home));
  const view = must(populationView(world, resident));
  assert.deepEqual(view.self, p);
  assert.equal(view.offers.length, workplace === null ? 4 : 5);
  if (workplace !== null) assert.ok(canEnterPlace(foundation, resident, workplace));
  assert.equal(
    world.housing.rights.some(
      (row) => row.holder === resident && row.kind === "OCCUPANCY" && row.place === home,
    ),
    true,
  );
}

function amount(world: VillagePopulation, resource: number) {
  return world.ledger.balances
    .filter((row) => row.resource === resource)
    .reduce((sum, row) => sum + row.amount, 0);
}

function names(world: VillagePopulation) {
  const catalog = z.array(z.string().min(1)).length(16).parse(readDocument("names"));
  const labels = world.people.map(({ nameId }) => catalog[nameId]);
  assert.ok(!labels.includes(undefined));
  const pair = world.people
    .filter((p) => p.nameId === world.people[0]?.nameId)
    .map((p) => p.resident);
  assert.ok(pair.length > 1);
  return { distinct: new Set(labels).size, label: labels[0], ids: pair.slice(0, 2) };
}

function summarize(world: VillagePopulation) {
  const hash = hashState(world);
  const { foundation, request, block } = world;
  const workers = world.people.filter((p) => p.occupation === "WORKER").length;
  const meeting = squareMeeting(world);
  const homonyms = names(world);
  for (const person of world.people) verifyPerson(world, person);
  const people = new Set(world.people.map((p) => p.resident)).size;
  assert.equal(people, request.population);
  assert.equal(meeting, people);
  assert.equal(workers, request.workers);
  assert.equal(foundation.kinship.length, request.children * request.parentsPerChild);
  assert.equal(world.family.events.length, request.children);
  assert.equal(hashState(world), hash);
  return {
    block,
    hash,
    people,
    homes: foundation.households.length,
    parents: foundation.kinship.length,
    workers,
    homonyms,
    meeting,
    cash: amount(world, 0),
    grain: amount(world, 1),
    food: amount(world, 4),
    water: amount(world, 5),
    nextFact: foundation.identities.nextFact,
    draws: world.draws.length,
    familyDraws: world.family.variation.length * 2,
    checked: true,
  };
}

function observeBoundary(world: VillagePopulation) {
  const events = [
    { fact: 900, at: 21600, resident: 307, kind: "VISIT" },
    ...Array.from({ length: 6 }, (_, i) => ({
      fact: 901 + i,
      at: 43200,
      resident: 300 + i,
      kind: "BIRTH",
    })),
    { fact: 907, at: 43200, resident: 306, kind: "ENTRY" },
    { fact: 908, at: 43200, resident: 0, kind: "DEATH" },
    { fact: 909, at: 43200, resident: 1, kind: "DEATH" },
    { fact: 910, at: 43200, resident: 307, kind: "END_VISIT" },
    { fact: 911, at: 64800, resident: 2, kind: "TRAVEL" },
  ];
  const census = must(measureVillagePopulation(world, { formatVersion: 1, until: 86401, events }));
  assert.equal(census.residents.personSeconds, 300 * 43200 + 305 * 43201);
  assert.equal(census.residents.peak, 305);
  assert.equal(census.transit.personSeconds, 21601);
  assert.equal(census.present.personSeconds, census.residents.personSeconds - 21601);
  assert.equal(census.visitors.personSeconds, 21600);
  return census;
}

function observeDescendant(world: VillagePopulation) {
  const opportunity = {
    fact: world.foundation.identities.nextFact,
    at: 0,
    carrier: 0,
    parents: [0],
    caregivers: [0],
    context: "STEADY",
    mode: "DIRECTED",
    outcome: "BIRTH",
  };
  const plan = { formatVersion: 1, opportunities: [opportunity], moves: [], losses: [] };
  const births = must(createVillageBirths(world, plan));
  const until = 240 * 86400;
  const [child] = must(advanceVillageBirths(births, until)).births;
  assert.ok(child);
  const { at, fact, resident, housing, ordinal } = child;
  const events = [{ at, fact, resident, kind: "BIRTH" }];
  const census = must(
    measureVillagePopulation(world, { formatVersion: 1, until: until + 1, events }),
  );
  assert.equal(census.residents.personSeconds, 300 * (until + 1) + 1);
  assert.equal(census.block, world.block);
  assert.equal(housing, "SETTLED");
  assert.equal(ordinal, 2);
  return { resident, ordinal, at, housing, block: census.block, count: census.residents.count };
}

/** Include every manifest and a separate same-size control with a new opening key. */
export function observeVillagePopulation() {
  const large = opening(300, 713);
  const openings = [summarize(opening(100, 711)), summarize(opening(200, 712)), summarize(large)];
  const control = must(generateVillagePopulation(populationPreset(300, { low: 714, high: 70 })));
  const census = observeBoundary(large);
  const descendant = observeDescendant(large);
  const blocks = [...openings.map((row) => row.block), control.block];
  const independentBlocks = new Set(blocks).size;
  assert.equal(independentBlocks, 4);
  const pilot = [...blocks, census.block, descendant.block].map((block) => ({
    block,
    part: "PILOT",
  }));
  assert.ok(checkPopulationPartitions(pilot));
  assert.ok(!checkPopulationPartitions([...pilot, { block: descendant.block, part: "RESERVE" }]));
  return { openings, independentBlocks, control: control.block, census, descendant };
}

if (import.meta.main) console.log(JSON.stringify(observeVillagePopulation(), null, 2));
