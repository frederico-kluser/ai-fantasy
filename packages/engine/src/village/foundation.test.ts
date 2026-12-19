import { describe, expect, it } from "vitest";

import {
  canEnterPlace,
  checkVillageFoundation,
  knowsPlaceOffer,
  ownedPlacesOfResident,
  presenceOfResident,
  presentResidentsAt,
  residenceOfResident,
} from "./foundation.ts";
import { parseVillageFoundation } from "./foundation-schema.ts";
import { instant } from "../../test/support/village.ts";
import {
  baseFoundation,
  foundationError,
  foundationWithCapacity,
  householdId,
  moveError,
  moveOk,
  occupancyCapacityFoundation,
  placeId,
  presenceConflictFoundation,
  residentId,
} from "../../test/support/village-foundation.ts";
import { cycleRows, missingReferenceRows } from "../../test/support/village-foundation-invalid.ts";

describe("village foundation (LAR-01)", () => {
  it("given the two-family foundation when checking the document then every initial bond is accepted", () => {
    const foundation = baseFoundation();

    expect(checkVillageFoundation(foundation)).toEqual({ ok: true, value: foundation });
  });

  it("given the two-family foundation when parsing its JSON round trip then the document is preserved", () => {
    const foundation = baseFoundation();
    const saved: unknown = JSON.parse(JSON.stringify(foundation));

    expect(parseVillageFoundation(saved)).toEqual({ ok: true, value: foundation });
  });

  it("given a resident who lives in a house owned by another when checking the foundation then the resident has no property and keeps the address", () => {
    const foundation = baseFoundation();

    expect(ownedPlacesOfResident(foundation, residentId(1))).toEqual([]);
    expect(residenceOfResident(foundation, residentId(1))).toBe(placeId(0));
    expect(presenceOfResident(foundation, residentId(1), instant(0))).toMatchObject({
      place: placeId(0),
      from: instant(0),
      until: instant(21_600),
    });
  });

  it("given an empty house when checking the foundation then it stays without residents, entry or knowledge", () => {
    const foundation = baseFoundation();

    expect(presentResidentsAt(foundation, placeId(2), instant(0))).toEqual([]);
    expect(canEnterPlace(foundation, residentId(0), placeId(2))).toBe(false);
    expect(canEnterPlace(foundation, residentId(4), placeId(2))).toBe(false);
    expect(knowsPlaceOffer(foundation, residentId(0), placeId(2), "SHELTER")).toBe(false);
  });

  it.each(missingReferenceRows())(
    "given a missing reference in a $name bond when parsing then the typed error names the bond",
    (row) => {
      expect(parseVillageFoundation(row.raw)).toMatchObject({ ok: false, error: row.error });
    },
  );

  it.each(cycleRows())(
    "given a family cycle between $name when parsing then FAMILY_CYCLE names the closing bond",
    (row) => {
      expect(parseVillageFoundation(row.raw)).toMatchObject({ ok: false, error: row.error });
    },
  );

  it("given a home with more resident bonds than capacity when checking then CAPACITY_EXCEEDED names the residence bond", () => {
    const failure = foundationError(foundationWithCapacity(baseFoundation(), 0, 3));

    expect(failure).toMatchObject({
      code: "CAPACITY_EXCEEDED",
      bond: { kind: "RESIDENCE", resident: residentId(3), household: householdId(0) },
      place: placeId(0),
      capacity: 3,
      count: 4,
    });
  });

  it("given more simultaneous occupants than the place capacity when checking then CAPACITY_EXCEEDED names the occupancy bond", () => {
    const failure = foundationError(occupancyCapacityFoundation());

    expect(failure).toMatchObject({
      code: "CAPACITY_EXCEEDED",
      bond: { kind: "OCCUPANCY", resident: residentId(7), place: placeId(4) },
      place: placeId(4),
      capacity: 1,
      count: 2,
    });
  });

  it("given a resident present at two places when checking then PRESENCE_CONFLICT names the second occupancy bond", () => {
    const failure = foundationError(presenceConflictFoundation());

    expect(failure).toMatchObject({
      code: "PRESENCE_CONFLICT",
      bond: { kind: "OCCUPANCY", resident: residentId(3), place: placeId(4) },
    });
  });

  it("given a resident moving to another household when moving residence then identity and id are preserved and the address changes", () => {
    const foundation = baseFoundation();
    const moved = moveOk(foundation, 3, 1);

    expect(moved.foundation.identities).toBe(foundation.identities);
    expect(moved.residence).toEqual({ resident: residentId(3), household: householdId(1) });
    expect(residenceOfResident(moved.foundation, residentId(3))).toBe(placeId(1));
    expect(presenceOfResident(moved.foundation, residentId(3), instant(0))).toBeNull();
    expect(residenceOfResident(foundation, residentId(3))).toBe(placeId(0));
  });

  it("given a destination home at capacity when moving a resident then CAPACITY_EXCEEDED names the new residence bond", () => {
    const foundation = foundationWithCapacity(baseFoundation(), 1, 4);
    const failure = moveError(foundation, 3, 1);

    expect(failure).toMatchObject({
      code: "CAPACITY_EXCEEDED",
      bond: { kind: "RESIDENCE", resident: residentId(3), household: householdId(1) },
      place: placeId(1),
      capacity: 4,
      count: 5,
    });
    expect(residenceOfResident(foundation, residentId(3))).toBe(placeId(0));
  });

  it("given an occupancy until 25200 when querying presence then the resident is present before the end and absent at the end", () => {
    const foundation = baseFoundation();

    expect(presenceOfResident(foundation, residentId(2), instant(25_199))).toMatchObject({
      place: placeId(0),
      until: instant(25_200),
    });
    expect(presenceOfResident(foundation, residentId(2), instant(25_200))).toBeNull();
    expect(presentResidentsAt(foundation, placeId(0), instant(21_600))).toEqual([residentId(2)]);
    expect(presenceOfResident(foundation, residentId(3), instant(0))).toBeNull();
  });

  it("given declared offers when querying knowledge and entry then knowing an offer does not grant access", () => {
    const foundation = baseFoundation();

    expect(knowsPlaceOffer(foundation, residentId(5), placeId(3), "WORK")).toBe(true);
    expect(canEnterPlace(foundation, residentId(5), placeId(3))).toBe(false);
    expect(knowsPlaceOffer(foundation, residentId(0), placeId(3), "WORK")).toBe(true);
    expect(canEnterPlace(foundation, residentId(0), placeId(3))).toBe(true);
    expect(knowsPlaceOffer(foundation, residentId(2), placeId(4), "LEISURE")).toBe(false);
    expect(knowsPlaceOffer(foundation, residentId(2), placeId(4), "MEET")).toBe(true);
  });

  it("given an unknown foundation version when parsing then it is UNSUPPORTED_FOUNDATION_VERSION", () => {
    expect(parseVillageFoundation({ ...baseFoundation(), formatVersion: 2 })).toMatchObject({
      ok: false,
      error: { code: "UNSUPPORTED_FOUNDATION_VERSION" },
    });
  });

  it("given presentation text in the foundation when parsing then it is INVALID_FOUNDATION", () => {
    expect(
      parseVillageFoundation({ ...baseFoundation(), description: "not canonical state" }),
    ).toMatchObject({
      ok: false,
      error: { code: "INVALID_FOUNDATION" },
    });
  });
});
