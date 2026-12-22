/** Directed household witness for VID-05, with compact checkpoints at each boundary. */
import { readFileSync } from "node:fs";
import {
  advanceVillageBirths,
  checkpointVillageBirths,
  createVillageBirths,
  createVillageFamily,
  createVillageHousing,
  createVillageLifeState,
  grantHousingRight,
  hashState,
  parseVillageFoundation,
  recordFamilyEvents,
  restoreVillageBirths,
  type LifeSeedResident,
  type VillageFoundation,
} from "@ai-fantasy/engine";
import {
  factId,
  instant,
  loadFoundation,
  loadOpening,
  placeId,
  residentId,
  unwrap,
} from "./village-housing-support.ts";

const raw: unknown = JSON.parse(
  readFileSync(new URL("../../eval/village/births/household.json", import.meta.url), "utf8"),
);
const CUTS = [10_368_000, 20_735_999, 20_736_000, 20_736_001] as const;
const END = 20_736_001;

function datedFoundation(adults: boolean) {
  const original = loadFoundation();
  const places = original.places.map((place) =>
    place.id === 1 ? { ...place, capacity: 6 } : place,
  );
  const residents = original.identities.residents.map((person) => {
    const years = person.id === 3 || person.id === 7 ? 55 : 30;
    const bornAt = instant(-years * 31_536_000);
    if (adults) return { ...person, bornAt, family: null, childOrdinal: null };
    return { ...person, bornAt: person.bornAt ?? bornAt };
  });
  return unwrap(
    parseVillageFoundation({
      ...original,
      kinship: adults ? [] : original.kinship,
      places,
      identities: { ...original.identities, residents },
    }),
  );
}

/** Return the shared dated founders before any of the VID-05 opportunities. */
export function openBirthHousehold(cohort: "FAMILY" | "ADULTS" = "FAMILY") {
  const foundation = datedFoundation(cohort === "ADULTS");
  const { calendar, identities, kinship } = foundation;
  const residents = identities.residents.map(({ id, bornAt }): LifeSeedResident => {
    if (bornAt === null) throw new Error("Missing founder date");
    return { resident: id, birth: { certainty: "EXACT", instant: bornAt } };
  });
  const life = unwrap(createVillageLifeState(calendar, identities, { residents }, instant(0)));
  const initial = unwrap(
    createVillageFamily(life, { key: { low: 17, high: 23 }, ancestry: kinship }),
  );
  const family =
    cohort === "ADULTS"
      ? initial
      : unwrap(
          recordFamilyEvents(life, initial, [
            {
              kind: "CARE",
              source: residentId(5),
              target: residentId(6),
              fact: factId(16),
              at: instant(0),
            },
          ]),
        );
  return { foundation, life, family, housing: openHomes(foundation) };
}

function openHomes(foundation: VillageFoundation) {
  const homes = unwrap(createVillageHousing(foundation, loadOpening()));
  const grant = unwrap(
    grantHousingRight(foundation, homes, {
      fact: factId(15),
      place: placeId(1),
      grantor: residentId(4),
      holder: residentId(0),
      kind: "USE",
      scope: "DWELLING",
      effectiveAt: instant(0),
      until: null,
      endCauses: ["CONTRACT_END", "VOLUNTARY_EXIT", "TERM_END"],
    }),
  );
  return grant.housing;
}

function replay() {
  const context = openBirthHousehold();
  const start = unwrap(createVillageBirths(context, raw));
  let current = start;
  const boundaries = [];
  for (const at of CUTS) {
    const reference = unwrap(advanceVillageBirths(start, at));
    const split = unwrap(advanceVillageBirths(current, at));
    const stored = JSON.stringify(checkpointVillageBirths(split));
    current = unwrap(restoreVillageBirths(context, JSON.parse(stored)));
    boundaries.push({
      at,
      direct: hashState(reference),
      restored: hashState(current),
      births: current.births.length,
    });
  }
  return { start, current, boundaries };
}

/** Compare every cut to a direct prefix, including the one prior to the birth. */
export function observeVillageBirths() {
  const { start, current, boundaries } = replay();
  const whole = unwrap(advanceVillageBirths(start, END));
  const child = whole.births[0];
  const need = whole.support.find((row) => row.dependent === child?.resident);
  return {
    initialResidents: start.life.residents.length,
    finalResidents: whole.life.residents.length,
    births: whole.births.length,
    child: child?.resident,
    household: child?.household,
    unassigned: need?.unassigned,
    initial: hashState(start),
    final: hashState(whole),
    reopened: hashState(current),
    boundaries,
    divergence: boundaries.find((row) => row.direct !== row.restored)?.at ?? null,
  };
}

/** Four natural opportunities use a separate opening. They never enter the directed count. */
export function openNaturalBirths() {
  const opportunities = [0, 1, 4, 5].map((carrier, index) => ({
    fact: 30 + index,
    at: 0,
    carrier,
    parents: [carrier],
    caregivers: [carrier],
    context: "STEADY",
    mode: "NATURAL",
  }));
  return unwrap(
    createVillageBirths(openBirthHousehold(), {
      formatVersion: 1,
      opportunities,
      moves: [],
      losses: [],
    }),
  );
}

/** Count the draws and outcomes independently from the directed case. */
export function observeNaturalBirths() {
  const initial = openNaturalBirths();
  const state = unwrap(advanceVillageBirths(initial, END));
  const decisions = state.cases.flatMap((row) => row.decisions);
  return {
    startDraws: decisions.filter((row) => row.stage === "START").length,
    started: initial.cases.filter((row) => row.phase === "EARLY").length,
    outcomeDraws: decisions.filter((row) => row.stage === "OUTCOME").length,
    births: state.births.length,
    phases: state.cases.map((row) => row.phase),
    hash: hashState(state),
  };
}

if (import.meta.main) {
  const observed = { ...observeVillageBirths(), natural: observeNaturalBirths() };
  const elapsed = Array.from({ length: 20 }, () => {
    const start = performance.now();
    observeVillageBirths();
    return performance.now() - start;
  }).sort((a, b) => a - b);
  const meanMs = elapsed.reduce((sum, ms) => sum + ms, 0) / elapsed.length;
  console.log(
    JSON.stringify({ ...observed, runs: elapsed.length, meanMs, p95Ms: elapsed[18] }, null, 2),
  );
}
