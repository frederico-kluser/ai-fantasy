import { describe, expect, it } from "vitest";
import { itemAt } from "../domain/lookup.ts";
import { hashState } from "../session/hash.ts";
import { value } from "../../test/support/village.ts";
import { boundary, crowded, population, total } from "../../test/support/village-population.ts";
import { createVillageBirths } from "./births.ts";
import { checkVillageFoundation } from "./foundation-check.ts";
import { parseVillageHousing } from "./housing-schema.ts";
import { parseVillageFamily } from "./family.ts";
import { parseVillageLedger } from "./ledger.ts";
import {
  generateVillagePopulation,
  measureVillagePopulation,
  parseVillagePopulation,
  populationPreset,
  populationView,
} from "./population.ts";

const request = populationPreset(100, { low: 711, high: 70 });

describe("village founding population (VIL-01)", () => {
  it("given one hundred founders when opened then each person has a home and the household records reconcile", () => {
    const state = population();
    expect(checkVillageFoundation(state.foundation).ok).toBe(true);
    expect(state.life.residents).toHaveLength(100);
    expect(state.foundation.residences).toHaveLength(100);
    expect(state.foundation.households).toHaveLength(25);
    expect(state.foundation.kinship).toHaveLength(50);
    expect(state.family.events).toHaveLength(25);
    expect(parseVillageFamily(state.family, state.life).ok).toBe(true);
    expect(parseVillageHousing(state.housing, state.foundation).ok).toBe(true);
    expect(parseVillageLedger(state.ledger).ok).toBe(true);
    expect(
      createVillageBirths(state, { formatVersion: 1, opportunities: [], moves: [], losses: [] }).ok,
    ).toBe(true);
    expect(state.ledger.accounts).toHaveLength(125);
    expect([0, 1, 4, 5].map((resource) => total(state, resource))).toEqual([3800, 600, 3000, 4500]);
  });

  it("given the same manifest when restored then the complete opening and block survive", () => {
    const state = population();
    expect(value(parseVillagePopulation(JSON.parse(JSON.stringify(state))))).toStrictEqual(state);
  });

  it("given plausible substitutions when reopening then misplaced ties, stock and receipts fail", () => {
    const state = population();
    const foundation = { ...state.foundation, kinship: state.foundation.kinship.slice(1) };
    const ledger = { ...state.ledger, balances: state.ledger.balances.slice(1) };
    const draws = state.draws.slice(1);
    expect(parseVillagePopulation({ ...state, foundation })).toMatchObject({
      error: { code: "OPENING_MISMATCH" },
    });
    expect(parseVillagePopulation({ ...state, ledger }).ok).toBe(false);
    expect(parseVillagePopulation({ ...state, draws }).ok).toBe(false);
    expect(parseVillagePopulation({ ...state, people: [], block: hashState([]) }).ok).toBe(false);
  });

  it("given independent seeds when repeated then ages, work and endowments differ without changing total cash", () => {
    const first = population();
    const second = population(100, 712);
    expect(second.block).not.toBe(first.block);
    expect(second.people.map((p) => p.age)).not.toEqual(first.people.map((p) => p.age));
    expect(second.people.map((p) => p.workplace)).not.toEqual(first.people.map((p) => p.workplace));
    expect(second.ledger.balances).not.toEqual(first.ledger.balances);
    expect(total(second, 0)).toBe(total(first, 0));
  });

  it("given repeated names when founding three hundred then stable identities remain available to large meetings", () => {
    const world = population(300, 713);
    expect(new Set(world.people.map((p) => p.nameId)).size).toBeLessThan(300);
    expect(new Set(world.people.map((p) => p.resident)).size).toBe(300);
    expect(crowded(world, world.square)).toBe(300);
    expect(crowded(world, itemAt(world.workshops, 0))).toBe(25);
  });

  it("given one hundred adults when living together then their home also accepts the whole group", () => {
    const world = value(
      generateVillagePopulation({ ...request, households: 1, children: 0, homeCapacity: 100 }),
    );
    expect(crowded(world, 0)).toBe(100);
    expect(world.family.events).toHaveLength(0);
  });

  it("given a private observer when consulting offers then no other home or internal data enters the personal view", () => {
    const world = population(200, 712);
    const before = hashState(world);
    const child = itemAt(world.people, 199);
    expect(value(populationView(world, 199))).toStrictEqual({
      self: child,
      offers: [
        { place: child.home, kind: "SHELTER", at: 0, source: "FOUNDATION", fidelity: 10000 },
        { place: child.home, kind: "MEAL", at: 0, source: "FOUNDATION", fidelity: 10000 },
        { place: world.square, kind: "LEISURE", at: 0, source: "FOUNDATION", fidelity: 10000 },
        { place: world.square, kind: "MEET", at: 0, source: "FOUNDATION", fidelity: 10000 },
      ],
    });
    expect(populationView(world, 200)).toMatchObject({ error: { code: "UNKNOWN_RESIDENT" } });
    expect(hashState(world)).toBe(before);
  });

  it.each([
    [{ population: 99 }, "FOUNDING_RANGE"],
    [{ population: 301 }, "FOUNDING_RANGE"],
    [{ population: 100.5 }, "INVALID_REQUEST"],
    [{ children: 26 }, "INFEASIBLE_KINSHIP"],
    [{ households: 60 }, "INFEASIBLE_KINSHIP"],
    [{ adultAge: { min: 18, max: 30 } }, "INFEASIBLE_KINSHIP"],
    [{ homeCapacity: 3 }, "INSUFFICIENT_HOUSING"],
    [{ workers: 76 }, "INSUFFICIENT_WORKERS"],
    [{ placesPerWorkshop: 24 }, "INSUFFICIENT_JOBS"],
    [{ resources: { ...request.resources, cashSpread: 81 } }, "INVALID_RESOURCES"],
    [{ nameCount: 0 }, "INVALID_REQUEST"],
    [{ text: "make this true" }, "INVALID_REQUEST"],
  ] as const)(
    "given %j when infeasible then generation returns %s without adjustment",
    (change, code) => {
      expect(generateVillagePopulation({ ...request, ...change })).toMatchObject({
        ok: false,
        error: { code },
      });
    },
  );

  it("given sparse households and one parent when founding then counts and child ordinals are exact", () => {
    const world = value(
      generateVillagePopulation({
        ...request,
        population: 101,
        households: 60,
        parentsPerChild: 1,
      }),
    );
    expect(world.foundation.kinship).toHaveLength(25);
    expect(world.people.filter((p) => p.occupation === "WORKER")).toHaveLength(50);
    expect(world.foundation.identities.residents.filter((p) => p.childOrdinal === 1)).toHaveLength(
      25,
    );
  });

  it("given six births two deaths and one entry when measuring then simultaneous facts share a peak and the inherited block", () => {
    const world = population(300, 713);
    const measured = value(measureVillagePopulation(world, boundary));
    expect(measured).toMatchObject({
      block: world.block,
      births: 6,
      deaths: 2,
      entries: 1,
      exits: 0,
      residents: {
        count: 305,
        peak: 305,
        personSeconds: 26136305,
        personDays: 302,
        remainderSeconds: 43505,
      },
      present: { count: 304, personSeconds: 26114704 },
      transit: { count: 1, personSeconds: 21601 },
      visitors: { count: 0, peak: 1, personSeconds: 21600 },
    });
    expect(
      value(measureVillagePopulation(world, { ...boundary, events: boundary.events.toReversed() })),
    ).toEqual(measured);
  });

  it("given a transit and an exit when their resident returns then the last second credits one place per person", () => {
    const world = population();
    const events = [
      { fact: 900, at: 1, resident: 7, kind: "TRAVEL" },
      { fact: 901, at: 2, resident: 7, kind: "RETURN" },
      { fact: 902, at: 2, resident: 8, kind: "EXIT" },
      { fact: 903, at: 3, resident: 8, kind: "ENTRY" },
    ];
    expect(
      value(measureVillagePopulation(world, { formatVersion: 1, until: 3, events })),
    ).toMatchObject({
      block: world.block,
      residents: { count: 100, personSeconds: 299 },
      present: { count: 100, personSeconds: 298 },
      transit: { count: 0, personSeconds: 1 },
    });
  });

  it.each([
    [{ fact: 911, at: 86401, resident: 3, kind: "EXIT" }, "DUPLICATE_FACT"],
    [{ fact: 1, at: 2, resident: 2, kind: "TRAVEL" }, "DUPLICATE_FACT"],
    [{ fact: 912, at: 86401, resident: 300, kind: "BIRTH" }, "INVALID_FLOW"],
    [{ fact: 912, at: 86401, resident: 0, kind: "ENTRY" }, "INVALID_FLOW"],
    [{ fact: 912, at: 86401, resident: 305, kind: "RETURN" }, "INVALID_FLOW"],
    [{ fact: 912, at: 86402, resident: 2, kind: "RETURN" }, "OUTSIDE_WINDOW"],
  ] as const)(
    "given %j when projecting inconsistent history then the census refuses %s",
    (extra, code) => {
      const events = [...boundary.events, extra];
      expect(measureVillagePopulation(population(300, 713), { ...boundary, events })).toMatchObject(
        { ok: false, error: { code } },
      );
    },
  );
});
