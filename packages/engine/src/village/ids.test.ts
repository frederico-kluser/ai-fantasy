import { describe, expect, it } from "vitest";

import {
  allocateVillageFact,
  registerHousehold,
  registerPlace,
  registerResident,
  type HouseholdId,
  type VillageFactId,
} from "./ids.ts";
import {
  addHousehold,
  addResident,
  allocateFact,
  identityRegistry,
  instant,
  REFORM_INSTANT,
  referenceCalendar,
  value,
} from "../../test/support/village.ts";

describe("village identities (TEM-01)", () => {
  it("given two homonyms in different families when registered then they have distinct stable ids", () => {
    const base = identityRegistry();
    const firstFamily = addHousehold(base);
    const secondFamily = addHousehold(firstFamily.registry);
    const ana = addResident(secondFamily.registry, {
      household: firstFamily.id,
      ordinal: 1,
    });
    const otherAna = addResident(ana.registry, {
      household: secondFamily.id,
      ordinal: 1,
    });
    const presentation = [
      { id: ana.id, name: "Ana" },
      { id: otherAna.id, name: "Ana" },
    ];

    expect(presentation.map(({ id }) => id)).toEqual([0, 1]);
    expect(JSON.stringify(otherAna.registry)).not.toContain("Ana");
  });

  it("given a birth record when registered then it keeps the absolute instant, the epoch and the local child ordinal", () => {
    const base = identityRegistry();
    const family = addHousehold(base);
    const child = addResident(family.registry, {
      household: family.id,
      ordinal: 1,
      bornAt: instant(REFORM_INSTANT),
    });

    expect(child.registry.epoch).toEqual(referenceCalendar().epoch);
    expect(child.registry.residents).toEqual([
      {
        id: child.id,
        createdBy: child.event,
        bornAt: instant(REFORM_INSTANT),
        family: family.id,
        childOrdinal: 1,
      },
    ]);
  });

  it("given the same creation event when registering again then the id is reused without consuming another identity", () => {
    const fact = allocateFact(identityRegistry());
    const registration = {
      creationEvent: fact.id,
      bornAt: null,
      family: null,
      childOrdinal: null,
    };
    const expected = {
      ...fact.registry,
      residents: [{ id: 0, createdBy: fact.id, bornAt: null, family: null, childOrdinal: null }],
      nextResident: 1,
    };
    const first = value(registerResident(fact.registry, registration));
    const second = value(registerResident(first.registry, registration));

    expect(first).toEqual({ registry: expected, id: 0 });
    expect(second).toEqual({ registry: expected, id: 0 });
  });

  it("given the same creation event with different birth data when registering then it is CREATION_EVENT_CONFLICT", () => {
    const fact = allocateFact(identityRegistry());
    const first = value(
      registerResident(fact.registry, {
        creationEvent: fact.id,
        bornAt: null,
        family: null,
        childOrdinal: null,
      }),
    );
    const conflicting = registerResident(first.registry, {
      creationEvent: fact.id,
      bornAt: instant(0),
      family: null,
      childOrdinal: null,
    });

    expect(conflicting).toEqual({ ok: false, error: "CREATION_EVENT_CONFLICT" });
  });

  it("given a reverse reading of the registry when registering the next resident then the id follows creation order", () => {
    const first = addResident(identityRegistry());
    const second = addResident(first.registry);
    const readBackwards = [...second.registry.residents].reverse().map(({ id }) => id);
    const third = addResident(second.registry);

    expect(readBackwards).toEqual([1, 0]);
    expect(third.id).toBe(2);
  });

  it("given a child ordinal already used in the family when registering another birth then it is CHILD_ORDINAL_TAKEN", () => {
    const family = addHousehold(identityRegistry());
    const first = addResident(family.registry, { household: family.id, ordinal: 1 });
    const fact = allocateFact(first.registry);
    const duplicate = registerResident(fact.registry, {
      creationEvent: fact.id,
      bornAt: null,
      family: family.id,
      childOrdinal: 1,
    });

    expect(duplicate).toEqual({ ok: false, error: "CHILD_ORDINAL_TAKEN" });
  });

  it("given another family when registering its first child then the local ordinal restarts at one", () => {
    const firstFamily = addHousehold(identityRegistry());
    const secondFamily = addHousehold(firstFamily.registry);
    const firstChild = addResident(secondFamily.registry, {
      household: firstFamily.id,
      ordinal: 1,
    });
    const otherChild = addResident(firstChild.registry, {
      household: secondFamily.id,
      ordinal: 1,
    });

    expect([firstChild.id, otherChild.id]).toEqual([0, 1]);
  });

  it("given an unknown household when registering a birth then it is UNKNOWN_HOUSEHOLD", () => {
    const fact = allocateFact(identityRegistry());
    const result = registerResident(fact.registry, {
      creationEvent: fact.id,
      bornAt: null,
      family: 99 as HouseholdId,
      childOrdinal: 1,
    });

    expect(result).toEqual({ ok: false, error: "UNKNOWN_HOUSEHOLD" });
  });

  it("given a creation event never allocated when registering then it is UNKNOWN_FACT", () => {
    const result = registerResident(identityRegistry(), {
      creationEvent: 0 as VillageFactId,
      bornAt: null,
      family: null,
      childOrdinal: null,
    });

    expect(result).toEqual({ ok: false, error: "UNKNOWN_FACT" });
  });

  it("given a household creation event when registered twice then the same id is returned without consuming another identity", () => {
    const base = identityRegistry();
    const fact = allocateFact(base);
    const household = value(registerHousehold(fact.registry, { creationEvent: fact.id }));
    const again = value(registerHousehold(household.registry, { creationEvent: fact.id }));

    expect(again.id).toBe(household.id);
    expect(again.registry).toBe(household.registry);
    expect(allocateVillageFact(base).ok).toBe(true);
  });

  it("given two places registered from different facts when reading back then place ids follow creation order and the first id stays stable", () => {
    const base = identityRegistry();
    const firstFact = allocateFact(base);
    const first = value(registerPlace(firstFact.registry, { creationEvent: firstFact.id }));
    const secondFact = allocateFact(first.registry);
    const second = value(registerPlace(secondFact.registry, { creationEvent: secondFact.id }));
    const again = value(registerPlace(second.registry, { creationEvent: firstFact.id }));

    expect([first.id, second.id, again.id]).toEqual([0, 1, 0]);
    expect(second.registry.places).toEqual([
      { id: first.id, createdBy: firstFact.id },
      { id: second.id, createdBy: secondFact.id },
    ]);
  });
});
