/** Directed and natural household controls for VID-05. */
import { SECONDS_PER_DAY } from "../../src/village/calendar.ts";
import { createVillageFamily, recordFamilyEvents } from "../../src/village/family.ts";
import { grantHousingRight, type VillageHousing } from "../../src/village/housing.ts";
import { createVillageLifeState, type LifeSeedResident } from "../../src/village/life.ts";
import { instant, value } from "./village.ts";
import { baseFoundation, factId, foundationWithPlace, residentId } from "./village-foundation.ts";
import { baseHousing, houseGrant } from "./village-housing.ts";

export const MID = 120 * SECONDS_PER_DAY;
export const DUE = 2 * MID;
export const OPPORTUNITY = {
  fact: 20,
  at: 0,
  carrier: 0,
  parents: [0],
  caregivers: [1],
  context: "STEADY",
  mode: "DIRECTED",
  outcome: "BIRTH",
};
export const MOVE = { fact: 21, at: MID, resident: 0, to: 1, dependents: [] };
export const LOSS = { fact: 22, at: DUE + 1, resident: 1 };

export function birthPlan(opportunity: unknown = OPPORTUNITY) {
  return { formatVersion: 1, opportunities: [opportunity], moves: [], losses: [] };
}

function datedFoundation(capacity: number) {
  const original = foundationWithPlace(baseFoundation(), 1, { capacity });
  const residents = original.identities.residents.map((person) => {
    const years = person.id === 3 || person.id === 7 ? 55 : 30;
    return { ...person, bornAt: person.bornAt ?? instant(-years * 365 * SECONDS_PER_DAY) };
  });
  return { ...original, identities: { ...original.identities, residents } };
}

/** Eight residents and one existing care link. Household 1 can admit resident 0. */
export function birthContext(capacity = 6) {
  const foundation = datedFoundation(capacity);
  const residents = foundation.identities.residents.map(({ id, bornAt }): LifeSeedResident => ({
    resident: id,
    birth: { certainty: "EXACT", instant: bornAt },
  }));
  const { calendar, identities, kinship } = foundation;
  const life = value(createVillageLifeState(calendar, identities, { residents }, instant(0)));
  const key = { low: 17, high: 23 };
  const initial = value(createVillageFamily(life, { key, ancestry: kinship }));
  const family = value(
    recordFamilyEvents(life, initial, [
      {
        kind: "CARE",
        source: residentId(5),
        target: residentId(6),
        at: instant(0),
        fact: factId(16),
      },
    ]),
  );
  const grant = houseGrant({ fact: 15, place: 1, grantor: 4, holder: 0 });
  const { housing } = value(grantHousingRight(foundation, baseHousing(foundation), grant));
  return { foundation, life, family, housing };
}

/** A nominal sponsor without occupancy at the destination. */
export function wrongSponsor(housing: VillageHousing) {
  const transitions = housing.transitions.map((event) =>
    event.kind === "BIRTH" ? { ...event, actor: residentId(1) } : event,
  );
  return { ...housing, transitions };
}
