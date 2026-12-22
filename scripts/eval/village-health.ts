/** Two helpers and two dependents, the closed R09 care control (VID-03). */
import { readFileSync } from "node:fs";

import {
  advanceVillageNeeds,
  createVillageNeeds,
  hashState,
  projectVillageHealth,
  startVillageActivity,
  type Result,
  type VillageHealthRequest,
  type VillageNeedsState,
} from "@ai-fantasy/engine";
import { z } from "zod";

import { openHousehold } from "./village-needs.ts";

const pair = z.tuple([z.uint32(), z.uint32()]);
const sample = z
  .strictObject({
    formatVersion: z.literal(1),
    place: z.uint32(),
    minutes: z.int().positive().max(120),
    partialMinutes: z.int().positive().max(120),
    helpers: pair,
    dependents: pair,
    links: z.tuple([pair, pair, pair]),
  })
  .refine((row) => new Set([...row.helpers, ...row.dependents]).size === 4)
  .refine((row) =>
    row.links.every(
      ([helper, person]) => row.helpers.includes(helper) && row.dependents.includes(person),
    ),
  )
  .parse(
    JSON.parse(
      readFileSync(new URL("../../eval/village/health/care.json", import.meta.url), "utf8"),
    ),
  );

type Booking = VillageHealthRequest["care"][number];

function checked<T>(result: Result<T, { readonly code: string }>): T {
  if (!result.ok) throw new Error(`Invalid VID-03 case: ${result.error.code}`);
  return result.value;
}

function openMember(base: VillageNeedsState, resident: number) {
  return checked(
    createVillageNeeds(base, {
      formatVersion: 1,
      resident,
      account: 0,
      currency: 0,
      food: 1,
      water: 2,
      levels: { fatigue: 0, hunger: 0, thirst: 0, hygiene: 0 },
      charges: [],
    }),
  );
}

function waiting(member: VillageNeedsState) {
  const until = member.life.instant + 60 * sample.minutes;
  const wait = checked(startVillageActivity(member, { activity: "WAIT", until }));
  return checked(advanceVillageNeeds(wait, until));
}

function booking(index: number, from: number, minutes: number): Booking {
  const link = sample.links[index];
  if (link === undefined) throw new Error("Missing care link");
  const [helper, dependent] = link;
  const fact = 100 + 3 * index;
  const until = from + 60 * minutes;
  return {
    fact,
    helper,
    dependent,
    helperStay: fact + 1,
    dependentStay: fact + 2,
    place: sample.place,
    accepted: true,
    bookedAt: from,
    from,
    until,
    received: { from, until },
  };
}

function observe(people: readonly VillageNeedsState[], from: number, care: Booking[]) {
  const episodes = sample.dependents.map((resident, index) => ({
    resident,
    fact: 80 + index,
    cause: "INJURY",
    from,
    until: from + 12_000,
  }));
  const book = { formatVersion: 1, episodes, care };
  const views = people.map((state) => checked(projectVillageHealth(state, book)));
  return {
    required: views.reduce((sum, view) => sum + view.care.required, 0),
    received: views.reduce((sum, view) => sum + view.care.received, 0),
    hash: hashState(views),
    first: views[0]?.care,
  };
}

// Exhaust every feasible bipartite assignment of this one equal-length block.
// This independent upper bound sees all links. No engine decision uses it.
function maximumMinutes(): number {
  let best = 0;
  for (const [first, a] of sample.links) {
    best = Math.max(best, sample.minutes);
    for (const [second, b] of sample.links) {
      if (first !== second && a !== b) best = 2 * sample.minutes;
    }
  }
  return best;
}

/** Compare observed deliveries with and without the first claim against the independent ceiling. */
export function observeVillageHealth() {
  const base = openHousehold();
  const from = base.life.instant;
  const initial = sample.dependents.map((id) => openMember(base, id));
  const people = initial.map(waiting);
  const care = sample.links.map((_, index) => booking(index, from, sample.minutes));
  const local = observe(people, from, care);
  const reversed = observe(people, from, [...care].reverse());
  const alternative = observe(people, from, care.slice(1));
  const partial = observe(people, from, [booking(0, from, sample.partialMinutes)]);
  const until = from + sample.minutes * 60;
  return {
    formatVersion: sample.formatVersion,
    from,
    until,
    required: local.required,
    local: local.received,
    alternative: alternative.received,
    ceiling: maximumMinutes(),
    partial: partial.first,
    hashes: {
      initial: hashState(initial),
      local: local.hash,
      reversed: reversed.hash,
      alternative: alternative.hash,
    },
    divergence: local.hash === reversed.hash ? null : [from, until],
  };
}

if (import.meta.main) {
  const result = observeVillageHealth();
  const elapsed = Array.from({ length: 20 }, () => {
    const start = performance.now();
    observeVillageHealth();
    return performance.now() - start;
  }).sort((a, b) => a - b);
  const meanMs = elapsed.reduce((sum, ms) => sum + ms, 0) / elapsed.length;
  console.log(
    JSON.stringify({ ...result, runs: elapsed.length, meanMs, p95Ms: elapsed[18] }, null, 2),
  );
}
