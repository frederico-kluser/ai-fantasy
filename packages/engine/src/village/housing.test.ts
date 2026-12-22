import { describe, expect, it } from "vitest";

import {
  checkVillageHousing,
  createVillageHousing,
  evictResident,
  exitHousing,
  grantHousingRight,
  houseSummary,
  housingSituation,
  moveWithDependents,
  noticesOfResident,
  occupancyTransitionsOf,
  parseVillageHousing,
  parseVillageHousingOpening,
  recordHousingNotice,
  rightsAt,
  rightsChainOfPlace,
  rightsInPeriod,
  rightsOfResident,
  transferHousingTitle,
  transitionsInPeriod,
} from "./housing.ts";
import { instant, value } from "../../test/support/village.ts";
import {
  baseFoundation,
  factId,
  foundationWithCapacity,
  placeId,
  residentId,
} from "../../test/support/village-foundation.ts";
import {
  activeRight,
  baseHousing,
  failure,
  grantOk,
  houseEviction,
  houseExit,
  houseGrant,
  houseMove,
  houseNotice,
  housingOpening,
  overlappingTitleHousing,
  titleTransfer,
} from "../../test/support/village-housing.ts";

describe("village housing rights (LAR-05)", () => {
  it("given the two-family foundation when opening housing then each house has owner, occupants, rights, cost and capacity", () => {
    const foundation = baseFoundation();
    const housing = baseHousing(foundation);

    expect(houseSummary(foundation, housing, placeId(0), instant(0))).toMatchObject({
      place: placeId(0),
      capacity: 5,
      cost: 600,
      owner: residentId(0),
      occupants: [residentId(0), residentId(1), residentId(2), residentId(3)],
    });
    expect(rightsAt(housing, instant(0))).toHaveLength(11);
    expect(checkVillageHousing(foundation, housing)).toEqual({ ok: true, value: housing });
  });

  it("given an occupied house when its title is sold then the buyer owns it and every occupant keeps housing", () => {
    const foundation = baseFoundation();
    const sold = value(
      transferHousingTitle(
        foundation,
        baseHousing(foundation),
        titleTransfer({ fact: 100, seller: 0, buyer: 4, at: 1000 }),
      ),
    );

    expect(houseSummary(foundation, sold.housing, placeId(0), instant(999))).toMatchObject({
      owner: residentId(0),
    });
    expect(houseSummary(foundation, sold.housing, placeId(0), instant(1000))).toMatchObject({
      owner: residentId(4),
      occupants: [residentId(0), residentId(1), residentId(2), residentId(3)],
    });
    expect(sold.transition).toMatchObject({
      kind: "TRANSFER",
      place: placeId(0),
      effectiveAt: instant(1000),
      cause: "TRANSFER",
      residents: [residentId(0), residentId(4)],
    });
    expect(foundation.identities.residents).toHaveLength(8);
    expect(sold.transition.ended).toEqual([activeRight(baseHousing(foundation), 0, "TITLE", 0).id]);
  });

  it("given an active use right when a title transfer tries to revoke it without contractual cause then RIGHT_NOT_ENDABLE names the rights chain and keeps title and right", () => {
    const foundation = baseFoundation();
    const granted = grantOk(foundation, baseHousing(foundation), {
      fact: 100,
      holder: 3,
      endCauses: ["CONTRACT_END", "VOLUNTARY_EXIT", "TERM_END"],
    });
    const useRight = activeRight(granted.housing, 3, "USE", instant(0));
    const titleRight = activeRight(granted.housing, 0, "TITLE", instant(1000));
    const error = failure(
      transferHousingTitle(
        foundation,
        granted.housing,
        titleTransfer({ fact: 101, seller: 0, buyer: 4, at: 1000, endRights: [useRight.id] }),
      ),
    );

    expect(error).toMatchObject({
      code: "RIGHT_NOT_ENDABLE",
      right: useRight.id,
      place: placeId(0),
      holder: residentId(3),
    });
    expect(error.chain).toEqual(rightsChainOfPlace(granted.housing, placeId(0), instant(1000)));
    expect(error.chain).toContain(titleRight.id);
    expect(error.chain).toContain(useRight.id);
    expect(houseSummary(foundation, granted.housing, placeId(0), instant(1000))).toMatchObject({
      owner: residentId(0),
    });
    expect(activeRight(granted.housing, 3, "USE", instant(1000)).end).toBeNull();
  });

  it("given a use right with a contractual transfer clause when the house is sold then the clause ends by TRANSFER and the occupant stays", () => {
    const foundation = baseFoundation();
    const granted = grantOk(foundation, baseHousing(foundation), {
      fact: 100,
      holder: 3,
      endCauses: ["TRANSFER", "CONTRACT_END", "VOLUNTARY_EXIT", "TERM_END"],
    });
    const useRight = activeRight(granted.housing, 3, "USE", instant(0));
    const sold = value(
      transferHousingTitle(
        foundation,
        granted.housing,
        titleTransfer({ fact: 101, seller: 0, buyer: 4, at: 1000, endRights: [useRight.id] }),
      ),
    );

    expect(sold.housing.rights.find((right) => right.id === useRight.id)).toMatchObject({
      end: { cause: "TRANSFER", at: instant(1000), fact: factId(101) },
    });
    expect(sold.transition.ended).toContain(useRight.id);
    expect(houseSummary(foundation, sold.housing, placeId(0), instant(1000))).toMatchObject({
      owner: residentId(4),
      occupants: [residentId(0), residentId(1), residentId(2), residentId(3)],
    });
  });

  it("given an occupied house when a title transfer tries to end an occupancy right then RESIDENT_ERASED names the chain and refuses", () => {
    const foundation = baseFoundation();
    const housing = baseHousing(foundation);
    const occupancy = activeRight(housing, 1, "OCCUPANCY", instant(0));
    const titleRight = activeRight(housing, 0, "TITLE", instant(0));
    const error = failure(
      transferHousingTitle(
        foundation,
        housing,
        titleTransfer({ fact: 100, seller: 0, buyer: 4, at: 1000, endRights: [occupancy.id] }),
      ),
    );

    expect(error).toMatchObject({
      code: "RESIDENT_ERASED",
      right: occupancy.id,
      holder: residentId(1),
      place: placeId(0),
    });
    expect(error.chain).toEqual(rightsChainOfPlace(housing, placeId(0), instant(1000)));
    expect(error.chain).toContain(titleRight.id);
    expect(houseSummary(foundation, housing, placeId(0), instant(0))?.owner).toBe(residentId(0));
    expect(activeRight(housing, 1, "OCCUPANCY", instant(1000)).end).toBeNull();
  });

  it("given an eviction requested by a resident without title when it is requested then EVICTION_NOT_AUTHORIZED names the chain and the occupant stays", () => {
    const foundation = baseFoundation();
    const housing = baseHousing(foundation);
    const titleRight = activeRight(housing, 0, "TITLE", instant(500));
    const occupancy = activeRight(housing, 1, "OCCUPANCY", instant(500));
    const error = failure(
      evictResident(
        foundation,
        housing,
        houseEviction({ fact: 100, requester: 5, resident: 1, place: 0, at: 500 }),
      ),
    );

    expect(error).toMatchObject({
      code: "EVICTION_NOT_AUTHORIZED",
      holder: residentId(5),
      resident: residentId(1),
      place: placeId(0),
    });
    expect(error.chain).toEqual(rightsChainOfPlace(housing, placeId(0), instant(500)));
    expect(error.chain).toContain(titleRight.id);
    expect(error.chain).toContain(occupancy.id);
    expect(activeRight(housing, 1, "OCCUPANCY", instant(500)).end).toBeNull();
  });

  it("given the title holder when they evict an occupant then the occupancy ends by EVICTION and the resident keeps existing with situation and alternatives", () => {
    const foundation = baseFoundation();
    const housing = baseHousing(foundation);
    const occupancy = activeRight(housing, 1, "OCCUPANCY", instant(0));
    const evicted = value(
      evictResident(
        foundation,
        housing,
        houseEviction({ fact: 100, requester: 0, resident: 1, place: 0, at: 500 }),
      ),
    );
    const situation = housingSituation(foundation, evicted.housing, residentId(1), instant(500));

    expect(evicted.housing.rights.find((right) => right.id === occupancy.id)).toMatchObject({
      end: { cause: "EVICTION", at: instant(500), fact: factId(100) },
    });
    expect(evicted.transition).toMatchObject({
      kind: "EVICTION",
      place: placeId(0),
      effectiveAt: instant(500),
      cause: "EVICTION",
      created: [],
      ended: [occupancy.id],
      residents: [residentId(1)],
    });
    expect(situation).toMatchObject({
      resident: residentId(1),
      housed: false,
      houses: [],
      rights: [],
    });
    expect(situation?.alternatives.map((alternative) => alternative.place)).toEqual([
      placeId(0),
      placeId(1),
      placeId(2),
    ]);
    expect(situation?.alternatives[0]).toMatchObject({ free: 2, cost: 600 });
    expect(foundation.identities.residents).toContainEqual(
      expect.objectContaining({ id: residentId(1) }),
    );
    expect(evicted.housing.rights.find((right) => right.id === occupancy.id)).toBeDefined();
  });

  it("given a resident invited by the title holder when moving with a dependent then both keep identity and receive occupancy at the destination", () => {
    const foundation = foundationWithCapacity(baseFoundation(), 1, 8);
    const housing = baseHousing(foundation);
    const invited = grantOk(foundation, housing, { fact: 100, place: 1, grantor: 4, holder: 0 });
    const moved = value(
      moveWithDependents(
        foundation,
        invited.housing,
        houseMove({ fact: 101, resident: 0, dependents: [2], to: 1, at: 1000 }),
      ),
    );

    expect(houseSummary(foundation, moved.housing, placeId(0), instant(1000))?.occupants).toEqual([
      residentId(1),
      residentId(3),
    ]);
    expect(houseSummary(foundation, moved.housing, placeId(1), instant(1000))?.occupants).toEqual([
      residentId(0),
      residentId(2),
      residentId(4),
      residentId(5),
      residentId(6),
      residentId(7),
    ]);
    expect(housingSituation(foundation, moved.housing, residentId(2), instant(1000))).toMatchObject(
      { housed: true, houses: [placeId(1)] },
    );
    expect(moved.transition).toMatchObject({
      kind: "MOVE",
      place: placeId(1),
      effectiveAt: instant(1000),
      cause: "VOLUNTARY_EXIT",
      residents: [residentId(0), residentId(2)],
    });
    expect(activeRight(moved.housing, 0, "TITLE", instant(1000)).id).toBe(
      activeRight(housing, 0, "TITLE", instant(0)).id,
    );
    expect(activeRight(moved.housing, 0, "USE", instant(1000)).id).toBe(
      activeRight(invited.housing, 0, "USE", instant(0)).id,
    );
    expect(foundation.identities.residents).toHaveLength(8);
  });

  it("given a full destination when moving with a dependent then CAPACITY_EXCEEDED names the destination and the state stays", () => {
    const foundation = baseFoundation();
    const housing = baseHousing(foundation);
    const invited = grantOk(foundation, housing, { fact: 100, place: 1, grantor: 4, holder: 0 });
    const error = failure(
      moveWithDependents(
        foundation,
        invited.housing,
        houseMove({ fact: 101, resident: 0, dependents: [2], to: 1, at: 1000 }),
      ),
    );

    expect(error).toMatchObject({
      code: "CAPACITY_EXCEEDED",
      place: placeId(1),
      capacity: 5,
      count: 6,
    });
    expect(error.chain).toContain(activeRight(invited.housing, 4, "OCCUPANCY", 1000).id);
    expect(houseSummary(foundation, invited.housing, placeId(1), instant(1000))?.occupants).toEqual(
      [residentId(4), residentId(5), residentId(6), residentId(7)],
    );
    expect(
      housingSituation(foundation, invited.housing, residentId(0), instant(1000)),
    ).toMatchObject({ houses: [placeId(0)] });
  });

  it("given a resident without the title when inviting another to the house then TITLE_REQUIRED names the chain and no right is created", () => {
    const foundation = baseFoundation();
    const housing = baseHousing(foundation);
    const error = failure(
      grantHousingRight(foundation, housing, houseGrant({ fact: 100, grantor: 1, holder: 5 })),
    );

    expect(error).toMatchObject({
      code: "TITLE_REQUIRED",
      holder: residentId(1),
      place: placeId(0),
    });
    expect(error.chain).toEqual(rightsChainOfPlace(housing, placeId(0), instant(0)));
    expect(rightsAt(housing, instant(0))).toHaveLength(11);
  });

  it("given a transfer and its use clause when notices arrive on later dates then learned dates do not change the effective date or validity", () => {
    const foundation = baseFoundation();
    const granted = grantOk(foundation, baseHousing(foundation), { fact: 100, holder: 3 });
    const useRight = activeRight(granted.housing, 3, "USE", instant(0));
    const sold = value(
      transferHousingTitle(
        foundation,
        granted.housing,
        titleTransfer({ fact: 101, seller: 0, buyer: 4, at: 1000 }),
      ),
    );
    const clauseNotice = value(
      recordHousingNotice(
        foundation,
        sold.housing,
        houseNotice({ fact: 103, resident: 3, right: useRight.id, learnedAt: 3000 }),
      ),
    );
    const saleNotice = value(
      recordHousingNotice(
        foundation,
        clauseNotice.housing,
        houseNotice({ fact: 102, resident: 3, transition: 101, learnedAt: 2000 }),
      ),
    );

    expect(noticesOfResident(saleNotice.housing, residentId(3))).toEqual([
      {
        fact: factId(102),
        resident: residentId(3),
        subject: { kind: "TRANSITION", fact: factId(101) },
        learnedAt: instant(2000),
      },
      {
        fact: factId(103),
        resident: residentId(3),
        subject: { kind: "RIGHT", right: useRight.id },
        learnedAt: instant(3000),
      },
    ]);
    expect(saleNotice.housing.rights).toEqual(clauseNotice.housing.rights);
    expect(houseSummary(foundation, saleNotice.housing, placeId(0), instant(1000))?.owner).toBe(
      residentId(4),
    );
    expect(activeRight(saleNotice.housing, 3, "USE", instant(3000)).id).toBe(useRight.id);
  });

  it("given an occupant when they leave voluntarily then the occupancy ends by VOLUNTARY_EXIT and the resident keeps existing with alternatives", () => {
    const foundation = baseFoundation();
    const housing = baseHousing(foundation);
    const occupancy = activeRight(housing, 2, "OCCUPANCY", instant(0));
    const exited = value(
      exitHousing(foundation, housing, houseExit({ fact: 100, resident: 2, at: 500 })),
    );

    expect(exited.housing.rights.find((right) => right.id === occupancy.id)).toMatchObject({
      end: { cause: "VOLUNTARY_EXIT", at: instant(500), fact: factId(100) },
    });
    expect(exited.transition).toMatchObject({
      kind: "EXIT",
      place: placeId(0),
      effectiveAt: instant(500),
      cause: "VOLUNTARY_EXIT",
      created: [],
      ended: [occupancy.id],
      residents: [residentId(2)],
    });
    expect(housingSituation(foundation, exited.housing, residentId(2), instant(500))).toMatchObject(
      { housed: false, houses: [], rights: [] },
    );
    expect(
      housingSituation(foundation, exited.housing, residentId(2), instant(500))?.alternatives,
    ).toHaveLength(3);
    expect(foundation.identities.residents).toHaveLength(8);
  });

  it("given a future sale already agreed when an earlier sale of the same house is attempted then TITLE_CONFLICT names the chain and keeps both schedules", () => {
    const foundation = baseFoundation();
    const first = value(
      transferHousingTitle(
        foundation,
        baseHousing(foundation),
        titleTransfer({ fact: 100, seller: 0, buyer: 4, at: 1000 }),
      ),
    );
    const bought = rightsOfResident(first.housing, residentId(4), instant(1000)).find(
      (right) => right.place === placeId(0) && right.kind === "TITLE",
    );
    const error = failure(
      transferHousingTitle(
        foundation,
        first.housing,
        titleTransfer({ fact: 101, seller: 0, buyer: 5, at: 500 }),
      ),
    );

    expect(error).toMatchObject({ code: "TITLE_CONFLICT", place: placeId(0) });
    expect(error.chain).toContain(bought?.id);
    expect(error.chain).toContain(activeRight(first.housing, 0, "TITLE", instant(500)).id);
    expect(houseSummary(foundation, first.housing, placeId(0), instant(500))?.owner).toBe(
      residentId(0),
    );
    expect(houseSummary(foundation, first.housing, placeId(0), instant(1000))?.owner).toBe(
      residentId(4),
    );
  });

  it("given a use right with an end instant when querying at the term then it is no longer active and the period query stops there", () => {
    const foundation = baseFoundation();
    const granted = grantOk(foundation, baseHousing(foundation), {
      fact: 100,
      holder: 3,
      until: 1000,
    });
    const useRight = activeRight(granted.housing, 3, "USE", instant(999));
    const atTerm = rightsAt(granted.housing, instant(1000));
    const afterTerm = rightsInPeriod(granted.housing, instant(1000), instant(2000));
    const beforeTerm = rightsInPeriod(granted.housing, instant(0), instant(1000));

    expect(atTerm.some((right) => right.id === useRight.id)).toBe(false);
    expect(afterTerm.some((right) => right.id === useRight.id)).toBe(false);
    expect(beforeTerm.some((right) => right.id === useRight.id)).toBe(true);
  });

  it("given the period around an eviction when reading the registry then the ended occupancy is inside the period only before its end", () => {
    const foundation = baseFoundation();
    const housing = baseHousing(foundation);
    const occupancy = activeRight(housing, 1, "OCCUPANCY", instant(0));
    const evicted = value(
      evictResident(
        foundation,
        housing,
        houseEviction({ fact: 100, requester: 0, resident: 1, place: 0, at: 500 }),
      ),
    );
    const before = rightsInPeriod(evicted.housing, instant(0), instant(500));
    const after = rightsInPeriod(evicted.housing, instant(500), instant(1000));

    expect(before.map((right) => right.id)).toContain(occupancy.id);
    expect(after.map((right) => right.id)).not.toContain(occupancy.id);
    expect(transitionsInPeriod(evicted.housing, instant(0), instant(1000))).toEqual([
      evicted.transition,
    ]);
    expect(occupancyTransitionsOf(evicted.housing, residentId(1))).toEqual([evicted.transition]);
    expect(transitionsInPeriod(evicted.housing, instant(501), instant(1000))).toEqual([]);
    expect(rightsOfResident(evicted.housing, residentId(1), instant(499))).toHaveLength(1);
    expect(rightsOfResident(evicted.housing, residentId(1), instant(500))).toEqual([]);
  });

  it("given a housing fact already used when another grant arrives then FACT_EXISTS keeps the state", () => {
    const foundation = baseFoundation();
    const granted = grantOk(foundation, baseHousing(foundation), { fact: 100, holder: 3 });
    const error = failure(
      grantHousingRight(foundation, granted.housing, houseGrant({ fact: 100, holder: 5 })),
    );

    expect(error).toEqual({ code: "FACT_EXISTS", fact: factId(100) });
    expect(rightsAt(granted.housing, instant(0))).toHaveLength(12);
  });

  it("given an unknown place or resident when querying then summary and situation are null and lists are empty", () => {
    const foundation = baseFoundation();
    const housing = baseHousing(foundation);

    expect(houseSummary(foundation, housing, placeId(99), instant(0))).toBeNull();
    expect(housingSituation(foundation, housing, residentId(99), instant(0))).toBeNull();
    expect(rightsChainOfPlace(housing, placeId(99), instant(0))).toEqual([]);
    expect(rightsOfResident(housing, residentId(99), instant(0))).toEqual([]);
    expect(rightsInPeriod(housing, instant(100), instant(50))).toEqual([]);
  });

  it("given two overlapping title rights in a handcrafted state when checking then TITLE_CONFLICT names the chain", () => {
    const foundation = baseFoundation();
    const housing = overlappingTitleHousing(foundation);
    const error = failure(checkVillageHousing(foundation, housing));

    expect(error).toMatchObject({ code: "TITLE_CONFLICT", place: placeId(0) });
    expect(error.chain).toContain(activeRight(housing, 0, "TITLE", instant(0)).id);
    expect(error.chain).toContain(
      housing.rights.find((right) => right.holder === residentId(4) && right.place === placeId(0))
        ?.id,
    );
  });

  it("given a housing state after a sale when serialized and parsed then the state is preserved", () => {
    const foundation = baseFoundation();
    const sold = value(
      transferHousingTitle(
        foundation,
        baseHousing(foundation),
        titleTransfer({ fact: 100, seller: 0, buyer: 4, at: 1000 }),
      ),
    );
    const saved: unknown = JSON.parse(JSON.stringify(sold.housing));

    expect(parseVillageHousing(saved, foundation)).toEqual({ ok: true, value: sold.housing });
  });

  it("given an unknown housing version when parsed then it is UNSUPPORTED_HOUSING_VERSION", () => {
    const foundation = baseFoundation();
    const raw = { ...baseHousing(foundation), formatVersion: 2 };

    expect(parseVillageHousing(raw, foundation)).toEqual({
      ok: false,
      error: { code: "UNSUPPORTED_HOUSING_VERSION" },
    });
  });

  it("given a housing state with a presentation field when parsed then the strict schema refuses it", () => {
    const foundation = baseFoundation();
    const raw = { ...baseHousing(foundation), narrative: "not canonical" };

    expect(parseVillageHousing(raw, foundation)).toEqual({
      ok: false,
      error: { code: "INVALID_HOUSING" },
    });
  });

  it("given the domestic opening when parsed and used to open housing then canonical costs are accepted and a non-home cost is refused", () => {
    const foundation = baseFoundation();
    const foreign = createVillageHousing(foundation, {
      ...housingOpening(),
      costs: [{ place: placeId(3), amount: 1 }],
    });

    expect(parseVillageHousingOpening(housingOpening())).toEqual({
      ok: true,
      value: housingOpening(),
    });
    expect(parseVillageHousingOpening({ ...housingOpening(), formatVersion: 2 })).toEqual({
      ok: false,
      error: { code: "UNSUPPORTED_HOUSING_VERSION" },
    });
    expect(parseVillageHousingOpening({ ...housingOpening(), narrative: "x" })).toEqual({
      ok: false,
      error: { code: "INVALID_HOUSING_OPENING" },
    });
    expect(foreign).toEqual({
      ok: false,
      error: { code: "INVALID_HOUSING_OPENING", field: "costs", place: placeId(3) },
    });
  });
});

describe("housing provenance", () => {
  it("given the foundation when an import drops its last occupancy then it is refused", () => {
    const foundation = baseFoundation();
    const home = baseHousing(foundation);
    const rights = home.rights.slice(0, -1);
    const result = parseVillageHousing({ ...home, rights, nextRight: rights.length }, foundation);
    expect(result).toMatchObject({ ok: false, error: { field: "foundation" } });
  });

  it("given an opening title when the owner changes without a sale then the import fails", () => {
    const foundation = baseFoundation();
    const home = baseHousing(foundation);
    const rights = [{ ...home.rights[0], holder: residentId(4) }, ...home.rights.slice(1)];
    expect(parseVillageHousing({ ...home, rights }, foundation)).toMatchObject({
      ok: false,
      error: { field: "foundation" },
    });
  });

  it("given a title when an import makes it expire without a sale then the import fails", () => {
    const foundation = baseFoundation();
    const home = baseHousing(foundation);
    const rights = [{ ...home.rights[0], until: instant(100) }, ...home.rights.slice(1)];
    expect(parseVillageHousing({ ...home, rights }, foundation)).toMatchObject({
      ok: false,
      error: { field: "until" },
    });
  });

  it("given an invitation when the grant disappears then the orphan right is refused", () => {
    const foundation = baseFoundation();
    const { housing } = grantOk(foundation, baseHousing(foundation), {});
    expect(parseVillageHousing({ ...housing, transitions: [] }, foundation)).toMatchObject({
      ok: false,
      error: { field: "created" },
    });
  });

  it("given a contract without a term clause when granting a fixed term then it fails", () => {
    const foundation = baseFoundation();
    const request = houseGrant({ endCauses: ["TRANSFER"], until: 100 });
    expect(grantHousingRight(foundation, baseHousing(foundation), request)).toMatchObject({
      ok: false,
      error: { field: "until" },
    });
  });

  it("given a simultaneous resale when querying a period then the intermediate title has no duration", () => {
    const foundation = baseFoundation();
    const home = baseHousing(foundation);
    const sold = value(transferHousingTitle(foundation, home, titleTransfer({})));
    const resale = titleTransfer({ seller: 4, buyer: 5, fact: 101 });
    const { housing } = value(transferHousingTitle(foundation, sold.housing, resale));
    const intermediate = sold.transition.created[0];
    expect(housing.transitions).toHaveLength(2);
    expect(
      rightsInPeriod(housing, instant(900), instant(1100)).map((right) => right.id),
    ).not.toContain(intermediate);
  });
});

describe("housing authorization history", () => {
  it("given a recorded move when a retroactive sale cancels its only invitation then the sale is refused", () => {
    const foundation = baseFoundation();
    const invite = grantOk(foundation, baseHousing(foundation), {
      place: 1,
      grantor: 4,
      holder: 0,
      from: 1,
      endCauses: ["TRANSFER"],
    });
    const moved = value(
      moveWithDependents(foundation, invite.housing, houseMove({ fact: 101, at: 3 })),
    );
    const sale = titleTransfer({
      place: 1,
      seller: 4,
      buyer: 5,
      at: 2,
      fact: 102,
      endRights: invite.transition.created,
    });
    expect(transferHousingTitle(foundation, moved.housing, sale)).toMatchObject({
      ok: false,
      error: { code: "MOVE_NOT_AUTHORIZED", fact: factId(101) },
    });
    expect(houseSummary(foundation, moved.housing, placeId(1), instant(3))?.owner).toBe(
      residentId(4),
    );
  });

  it("given an imported sale when the sole seller is also the buyer then it is refused", () => {
    const foundation = baseFoundation();
    const { housing, transition } = value(
      transferHousingTitle(foundation, baseHousing(), titleTransfer({})),
    );
    const buyer = housing.rights.at(-1);
    const rights = [...housing.rights.slice(0, -1), { ...buyer, holder: residentId(0) }];
    const transitions = [{ ...transition, residents: [residentId(0)] }];
    expect(parseVillageHousing({ ...housing, rights, transitions }, foundation)).toMatchObject({
      ok: false,
      error: { code: "TRANSFER_NOT_AUTHORIZED" },
    });
  });

  it("given an eviction when a saved actor lacks title then importing it is refused", () => {
    const foundation = baseFoundation();
    const { housing, transition } = value(
      evictResident(foundation, baseHousing(), houseEviction({})),
    );
    const transitions = [{ ...transition, actor: residentId(4) }];
    expect(parseVillageHousing({ ...housing, transitions }, foundation)).toMatchObject({
      ok: false,
      error: { code: "EVICTION_NOT_AUTHORIZED" },
    });
  });
});
