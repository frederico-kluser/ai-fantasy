/** Closed household witness for VID-02. Only the optional CLI measures elapsed time. */
import { readFileSync } from "node:fs";

import {
  LIFE_STEPS,
  advanceVillageNeeds,
  balanceOf,
  careDependencyOf,
  createVillageLedger,
  createVillageLifeState,
  createVillageNeeds,
  emptyVillageVisits,
  hashState,
  parseVillageFoundation,
  parseVillageLedgerFoundation,
  startVillageActivity,
  type Instant,
  type LifeSeedResident,
  type Result,
  type VillageFoundation,
  type VillageNeedsState,
} from "@ai-fantasy/engine";
import { z } from "zod";

import { loadFoundation, loadOpening } from "./village-ledgers.ts";

const input = z
  .strictObject({
    begin: z.uint32(),
    opening: z.unknown(),
    meal: z.unknown(),
    rest: z.unknown(),
  })
  .parse(
    JSON.parse(readFileSync(new URL("../../eval/village/needs/day.json", import.meta.url), "utf8")),
  );

function checked<T>(result: Result<T, { readonly code: string }>): T {
  if (!result.ok) throw new Error(`Invalid VID-02 fixture: ${result.error.code}`);
  return result.value;
}

function lifeAtStart(foundation: VillageFoundation) {
  const step = 8;
  const profile = LIFE_STEPS[step];
  if (profile === undefined) throw new Error("Missing founder profile");
  const { stage, capabilities } = profile;
  const position = { step, stage, capabilities, care: careDependencyOf(capabilities) };
  const residents = foundation.identities.residents.map(({ id, bornAt }): LifeSeedResident =>
    bornAt === null
      ? { resident: id, birth: { certainty: "UNKNOWN" }, position }
      : { resident: id, birth: { certainty: "EXACT", instant: bornAt } },
  );
  return checked(
    createVillageLifeState(
      foundation.calendar,
      foundation.identities,
      { residents },
      input.begin as Instant,
    ),
  );
}

/** Shared VID-02 household with validated ages and stocks, also used by VID-03. */
export function openHousehold() {
  const base = loadFoundation();
  const places = base.places.map((place) =>
    place.id === 0
      ? { ...place, offers: [...place.offers, { kind: "MEAL", knownBy: [0] }] }
      : place,
  );
  const foundation = checked(parseVillageFoundation({ ...base, places }));
  const domestic = loadOpening();
  const stock = checked(
    parseVillageLedgerFoundation({
      ...domestic,
      resources: [...domestic.resources, { resource: 2, kind: "GOODS" }],
      balances: [
        { account: 0, resource: 0, amount: 20 },
        { account: 0, resource: 1, amount: 1 },
        { account: 0, resource: 2, amount: 2 },
        { account: 1, resource: 0, amount: 130 },
      ],
    }),
  );
  const ledger = checked(createVillageLedger(foundation, stock));
  const life = lifeAtStart(foundation);
  return checked(
    createVillageNeeds({ foundation, life, ledger, visits: emptyVillageVisits() }, input.opening),
  );
}

function runInterval(start: VillageNeedsState, action: unknown, split: boolean) {
  const active = checked(startVillageActivity(start, action));
  if (active.active === null) throw new Error("Missing activity");
  if (!split) return checked(advanceVillageNeeds(active, active.active.until));
  let state = active;
  while (state.active !== null) state = checked(advanceVillageNeeds(state, state.life.instant + 1));
  return state;
}

/** Compare the complete state at both boundaries, with one-second cuts as the control. */
export function observeVillageNeeds() {
  const opening = openHousehold();
  const meal = runInterval(opening, input.meal, false);
  const splitMeal = runInterval(opening, input.meal, true);
  const end = runInterval(meal, input.rest, false);
  const splitEnd = runInterval(splitMeal, input.rest, true);
  const continuous = hashState(end);
  const split = hashState(splitEnd);
  const mealChanged = hashState(meal) !== hashState(splitMeal);
  const divergence = mealChanged ? "MEAL" : continuous !== split ? "REST" : null;
  return {
    initial: hashState(opening),
    continuous,
    split,
    divergence,
    formatVersion: end.formatVersion,
    profile: end.profile,
    begin: opening.life.instant,
    stop: end.life.instant,
    urgent: end.history.at(-1)?.urgent,
    hunger: end.levels.hunger,
    remainders: end.remainders,
    food: balanceOf(end.ledger, end.account, end.food),
    water: balanceOf(end.ledger, end.account, end.water),
    consumptionCount: end.ledger.receipts.filter((row) => row.kind === "LOSS").length,
  };
}

if (import.meta.main) {
  const result = observeVillageNeeds();
  const elapsed = Array.from({ length: 20 }, () => {
    const start = performance.now();
    observeVillageNeeds();
    return performance.now() - start;
  }).sort((a, b) => a - b);
  const meanMs = elapsed.reduce((sum, ms) => sum + ms, 0) / elapsed.length;
  console.log(
    JSON.stringify({ ...result, runs: elapsed.length, meanMs, p95Ms: elapsed[18] }, null, 2),
  );
}
