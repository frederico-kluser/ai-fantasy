import { describe, expect, it } from "vitest";

import { parseVillageFoundation } from "@ai-fantasy/engine";

import { loadFixtureRaw, loadFoundation, observeFoundation } from "./village-foundation.ts";

describe("two-family village foundation scenario (LAR-01)", () => {
  it("given the checked-in two-family fixture when parsing then the document is accepted with its initial bonds", () => {
    expect(parseVillageFoundation(loadFixtureRaw())).toMatchObject({ ok: true });
    const observation = observeFoundation(loadFoundation());

    expect(observation).toMatchObject({
      residents: 8,
      households: 2,
      places: 5,
      kinship: 6,
      residences: 8,
      ownerships: 3,
    });
  });

  it("given the two-family fixture when observing the household cases then the propertyless resident, the empty house and the absent relatives are explicit", () => {
    const observation = observeFoundation(loadFoundation());

    expect(observation.withoutProperty).toEqual({
      resident: 1,
      owned: [],
      residence: 0,
    });
    expect(observation.emptyHouse).toEqual({
      present: [],
      allowed: 0,
      knowsShelter: false,
      occupancy: 0,
    });
    expect(observation.presentAtZero).toEqual([
      { place: 0, residents: [0, 1, 2] },
      { place: 1, residents: [4, 5, 6] },
      { place: 2, residents: [] },
      { place: 3, residents: [] },
      { place: 4, residents: [] },
    ]);
    expect(observation.absent).toEqual([3, 7]);
  });

  it("given the two-family fixture when observing offers, occupancy end and the address change then knowledge, entry, the end boundary and identity stay distinct", () => {
    const observation = observeFoundation(loadFoundation());

    expect(observation.workshop).toEqual({
      knowsWork: true,
      canEnter: false,
      workerKnowsWork: true,
      workerCanEnter: true,
    });
    expect(observation.occupancyUntil).toBe(25_200);
    expect(observation.presentAtOccupancyEnd).toBe(false);
    expect(observation.movedRelative).toEqual({
      idPreserved: true,
      identityRegistryPreserved: true,
      residenceBefore: 0,
      residenceAfter: 1,
      present: false,
    });
  });

  it("given the same fixture when observing twice then every field is identical", () => {
    expect(observeFoundation(loadFoundation())).toEqual(observeFoundation(loadFoundation()));
  });
});
