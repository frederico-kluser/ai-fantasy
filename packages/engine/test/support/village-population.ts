/** Synthetic inputs for VIL-01. Changes here are receipts read by the census. */
import { itemAt } from "../../src/domain/lookup.ts";
import {
  generateVillagePopulation,
  populationPreset,
  type VillagePopulation,
} from "../../src/village/population.ts";
import { parseVillageVisits } from "../../src/village/visits-schema.ts";
import { value } from "./village.ts";

export function population(count = 100, low = 711) {
  return value(generateVillagePopulation(populationPreset(count, { low, high: 70 })));
}

export function crowded(world: VillagePopulation, place: number) {
  const attention = itemAt(world.foundation.places, place).allowed;
  const first = world.foundation.identities.nextFact;
  const range = { place, from: 1, until: 11 };
  const stays = attention.map((resident, index) => ({
    ...range,
    resident,
    eventId: first + index,
    activity: "VISIT",
  }));
  const meeting = { ...range, eventId: first + stays.length, attention };
  return itemAt(
    value(parseVillageVisits({ ...world.visits, stays, meetings: [meeting] }, world.foundation))
      .meetings,
    0,
  ).attention.length;
}

export const boundary = {
  formatVersion: 1,
  until: 86401,
  events: [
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
  ],
};

export function total(world: VillagePopulation, resource: number) {
  return world.ledger.balances
    .filter((row) => row.resource === resource)
    .reduce((sum, row) => sum + row.amount, 0);
}
