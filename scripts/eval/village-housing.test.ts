import { describe, expect, it } from "vitest";

import { loadFoundation, loadOpeningRaw, observeVillageHousing } from "./village-housing.ts";

describe("domestic village housing scenario (LAR-05)", () => {
  it("given the two-family foundation and domestic opening when opening housing then houses, rights and costs are fixed", () => {
    const observation = observeVillageHousing();

    expect(observation.opening).toEqual({
      rights: 11,
      houses: [
        { owner: 0, occupants: [0, 1, 2, 3], cost: 600, capacity: 5 },
        { owner: 4, occupants: [4, 5, 6, 7], cost: 900, capacity: 5 },
        { owner: null, occupants: [], cost: 400, capacity: 2 },
      ],
    });
    expect(observation.invitation).toMatchObject({
      fact: 100,
      kind: "GRANT",
      right: 11,
      scope: "DWELLING",
      endCauses: ["CONTRACT_END", "VOLUNTARY_EXIT", "TERM_END"],
    });
  });

  it("given an active use right when the title is sold and its revocation is attempted then the sale preserves occupants and the refusal names the chain", () => {
    const observation = observeVillageHousing();

    expect(observation.sale).toMatchObject({
      refused: {
        code: "RIGHT_NOT_ENDABLE",
        right: 11,
        chain: [0, 11, 3, 4, 5, 6],
      },
      ownerBefore: 0,
      ownerAfter: 4,
      occupantsAfter: [0, 1, 2, 3],
      useRightStillActive: true,
      identityCount: 8,
      transition: {
        kind: "TRANSFER",
        cause: "TRANSFER",
        effectiveAt: 1000,
        created: [12],
        ended: [0],
      },
    });
  });

  it("given later knowledge notices when they are recorded then the effective sale and the clause remain unchanged", () => {
    const observation = observeVillageHousing();

    expect(observation.notices).toMatchObject({
      saleEffectiveAt: 1000,
      notices: [
        {
          fact: 103,
          resident: 3,
          subject: { kind: "TRANSITION", fact: 102 },
          learnedAt: 2000,
        },
        {
          fact: 104,
          resident: 3,
          subject: { kind: "RIGHT", right: 11 },
          learnedAt: 3000,
        },
      ],
      rightsUnchanged: true,
      ownerAtEffective: 4,
      clauseActiveAtLearned: true,
    });
  });

  it("given an unauthorized eviction request and an authorized one then the first is refused and the evicted resident keeps a situation and alternatives", () => {
    const observation = observeVillageHousing();

    expect(observation.eviction).toMatchObject({
      unauthorized: {
        code: "EVICTION_NOT_AUTHORIZED",
        holder: 5,
        resident: 1,
        place: 0,
        chain: [12, 11, 3, 4, 5, 6],
      },
      occupiedAfterRefusal: true,
      authorized: {
        kind: "EVICTION",
        cause: "EVICTION",
        effectiveAt: 2000,
        ended: [4],
        residents: [1],
      },
      situation: {
        housed: false,
        houses: [],
        rights: 0,
        alternatives: [
          { place: 0, free: 2, cost: 600, owner: 4 },
          { place: 1, free: 1, cost: 900, owner: 4 },
          { place: 2, free: 2, cost: 400, owner: null },
        ],
      },
      identityCount: 8,
    });
  });

  it("given an invitation by the title holder when the principal moves with a dependent then both move and keep identity", () => {
    const observation = observeVillageHousing();

    expect(observation.move).toMatchObject({
      invitation: { fact: 107, created: [13] },
      move: {
        kind: "MOVE",
        cause: "VOLUNTARY_EXIT",
        effectiveAt: 2500,
        residents: [5, 6],
        created: [14, 15],
        ended: [8, 9],
      },
      house0Occupants: [0, 2, 3, 5, 6],
      house1Occupants: [4, 7],
      dependent: { housed: true, houses: [0], rights: 1 },
      identityCount: 8,
    });
  });

  it("given the registry by period when reading transitions and rights then occupancy transitions and period counts are stable", () => {
    const observation = observeVillageHousing();

    expect(observation.period).toEqual({
      transitions: [
        { fact: 100, kind: "GRANT", effectiveAt: 0, cause: null },
        { fact: 102, kind: "TRANSFER", effectiveAt: 1000, cause: "TRANSFER" },
        { fact: 107, kind: "GRANT", effectiveAt: 1000, cause: null },
        { fact: 106, kind: "EVICTION", effectiveAt: 2000, cause: "EVICTION" },
        { fact: 108, kind: "MOVE", effectiveAt: 2500, cause: "VOLUNTARY_EXIT" },
      ],
      occupancyOfResident1: [106],
      occupancyOfResident5: [108],
      rightsInPeriods: [12, 13, 12, 12],
    });
  });

  it("given the final housing state when checking and parsing then it closes, round-trips and lists every fact once", () => {
    const observation = observeVillageHousing();

    expect(observation.final).toEqual({
      checkOk: true,
      roundTrip: true,
      rights: 16,
      transitions: 5,
      notices: 2,
      nextRight: 16,
    });
  });

  it("given the checked-in opening when parsing then it is canonical and the foundation fixture is valid", () => {
    expect(loadOpeningRaw()).toMatchObject({ formatVersion: 1 });
    expect(loadFoundation().identities.households).toHaveLength(2);
  });

  it("given the same fixtures when observing twice then every field is identical", () => {
    expect(observeVillageHousing()).toEqual(observeVillageHousing());
  });

  it("given a completed domestic scenario when storing the evidence then both endpoint hashes are present", () => {
    const { hashes } = observeVillageHousing();
    expect(hashes.initial).toMatch(/^[0-9a-f]{16}$/);
    expect(hashes.final).toMatch(/^[0-9a-f]{16}$/);
    expect(hashes.final).not.toBe(hashes.initial);
  });
});
