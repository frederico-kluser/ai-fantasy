import { describe, expect, it } from "vitest";

import { itemAt } from "../domain/lookup.ts";
import { div } from "../domain/math.ts";
import { hashState } from "../session/hash.ts";
import { advanceLife } from "./life.ts";
import {
  createVillageFamily,
  familyAt,
  parseVillageFamily,
  recordFamilyEvents,
  type FamilyLinkKind,
} from "./family.ts";
import { instant, startOfDay, value } from "../../test/support/village.ts";
import { factId, parentOf, residentId } from "../../test/support/village-foundation.ts";
import { createLife, lifeFixture } from "../../test/support/village-life.ts";

const cohort = lifeFixture([
  { kind: "EXACT", instant: startOfDay(-5 * 365) },
  { kind: "EXACT", instant: startOfDay(-3 * 365) },
  { kind: "EXACT", instant: startOfDay(-36 * 365) },
  { kind: "EXACT", instant: startOfDay(-37 * 365) },
  { kind: "APPROXIMATE", interval: { earliest: startOfDay(-15000), latest: startOfDay(-14000) } },
  { kind: "UNKNOWN", step: 7 },
]);
const life = createLife(cohort, instant(0));
const later = value(advanceLife(life, instant(10)));
const ancestry = [parentOf(2, 0), parentOf(2, 1), parentOf(3, 0), parentOf(3, 1)];
const key = { low: 101, high: 202 };

function open() {
  return value(createVillageFamily(life, { key, ancestry }));
}

function link(kind: FamilyLinkKind, fact: number, source: number, target: number, at = 0) {
  return {
    kind,
    fact: factId(fact),
    source: residentId(source),
    target: residentId(target),
    at: instant(at),
  };
}

const adoption = link("ADOPTION", 10, 4, 0);
const legal = link("LEGAL_PARENT", 11, 4, 0);
const care = link("CARE", 12, 5, 0);
const shared = link("COHABITATION", 13, 4, 0);
const closeCare = { kind: "END", fact: factId(14), link: care.fact, at: instant(10) } as const;
const closeShared = { kind: "END", fact: factId(15), link: shared.fact, at: instant(10) } as const;

describe("village families (VID-04)", () => {
  it("given adoption alone when reading the household ties then no other role is inferred", () => {
    const family = value(recordFamilyEvents(life, open(), [adoption]));

    expect(familyAt(family, residentId(0), instant(0))).toMatchObject({
      parents: [2, 3],
      adopters: [4],
      legalParents: [],
      caregivers: [],
      housemates: [],
    });
    expect(family.variation).toEqual(open().variation);
  });

  it("given a move and new carer when the old ties end then parentage and earlier care remain visible", () => {
    const first = value(recordFamilyEvents(life, open(), [adoption, legal, care, shared]));
    const family = value(
      recordFamilyEvents(later, first, [
        closeCare,
        closeShared,
        link("CARE", 16, 4, 0, 10),
        link("COHABITATION", 17, 0, 2, 10),
      ]),
    );

    expect(familyAt(family, residentId(0), instant(9))).toMatchObject({
      parents: [2, 3],
      legalParents: [4],
      adopters: [4],
      caregivers: [5],
      housemates: [4],
    });
    expect(familyAt(family, residentId(0), instant(10))).toMatchObject({
      parents: [2, 3],
      legalParents: [4],
      adopters: [4],
      caregivers: [4],
      housemates: [2],
    });
    expect(familyAt(family, residentId(2), instant(10))?.housemates).toEqual([0]);
    expect(familyAt(family, residentId(4), instant(10))).toMatchObject({
      adoptedChildren: [0],
      legalChildren: [0],
      dependents: [0],
      children: [],
    });
    expect(first.events).toHaveLength(4);
  });

  it("given siblings with different homes when sampling then shared input and personal draws stay separate", () => {
    const family = value(
      recordFamilyEvents(life, open(), [shared, link("COHABITATION", 14, 3, 1)]),
    );
    const older = itemAt(family.variation, 0);
    const younger = itemAt(family.variation, 1);
    const first = itemAt(family.variation, 2);
    const second = itemAt(family.variation, 3);
    expect(older.novelty.origin).toBe(younger.novelty.origin);
    expect(older.novelty.origin).toBe(div(first.novelty.value + second.novelty.value, 2));
    expect(older.novelty.receipt.address).toMatchObject({
      domain: "DIRECT_CHOICE",
      entity: 0,
      purpose: 40,
    });
    expect(younger.rhythm.receipt.address).toMatchObject({ entity: 1, purpose: 41 });
    expect(older.novelty.value).not.toBe(younger.novelty.value);
    expect(familyAt(family, residentId(0), instant(0))?.housemates).toEqual([4]);
    expect(familyAt(family, residentId(1), instant(0))?.housemates).toEqual([3]);
    expect(family.variation).toEqual(open().variation);
  });

  it("given a different insertion order when reopening and repeating the events then hashes and receipts agree", () => {
    const inverted = value(createVillageFamily(life, { key, ancestry: [...ancestry].reverse() }));
    const restored = value(parseVillageFamily(JSON.parse(JSON.stringify(inverted)), life));
    const repeated = value(recordFamilyEvents(later, restored, [care, closeCare]));
    const prefix = value(recordFamilyEvents(life, open(), [care]));
    const split = value(recordFamilyEvents(later, prefix, [closeCare]));

    expect(hashState(repeated)).toBe(hashState(split));
    expect(repeated).toStrictEqual(split);
  });

  it("given three generations when an ancestor is made a descendant then a cycle is reported before any draw", () => {
    const bonds = [parentOf(2, 0), parentOf(0, 1), parentOf(1, 2)];
    expect(createVillageFamily(life, { key, ancestry: bonds })).toMatchObject({
      ok: false,
      error: { code: "FAMILY_CYCLE", bond: parentOf(2, 0) },
    });
  });

  it("given a child when asked to adopt their parent then the rejected fact names a cycle", () => {
    const impossible = link("ADOPTION", 28, 0, 2);
    const previous = open();
    expect(recordFamilyEvents(life, previous, [impossible])).toMatchObject({
      ok: false,
      error: { code: "FAMILY_CYCLE", fact: factId(28) },
    });
    expect(previous.events).toEqual([]);
  });

  it("given only two years between births when recording parentage then the impossible age is refused", () => {
    expect(createVillageFamily(life, { key, ancestry: [parentOf(0, 1)] })).toMatchObject({
      ok: false,
      error: { code: "IMPOSSIBLE_AGE", bond: parentOf(0, 1) },
    });
  });

  it("given an unknown birth when checking parentage then an adult position supplies no invented date", () => {
    expect(createVillageFamily(life, { key, ancestry: [parentOf(5, 1)] })).toMatchObject({
      ok: false,
      error: { code: "UNVERIFIED_AGE", bond: parentOf(5, 1) },
    });
  });

  it("given a missing relative when opening a graph then no resident is invented", () => {
    expect(createVillageFamily(life, { key, ancestry: [parentOf(15, 0)] })).toMatchObject({
      ok: false,
      error: { code: "UNKNOWN_RESIDENT" },
    });
  });

  it("given duplicate ancestry when opening then a parent cannot count twice", () => {
    expect(
      createVillageFamily(life, { key, ancestry: [parentOf(2, 0), parentOf(2, 0)] }),
    ).toMatchObject({
      ok: false,
      error: { code: "DUPLICATE_BOND" },
    });
  });

  it("given a closed care assignment when closing again then the new fact is rejected", () => {
    const closed = value(recordFamilyEvents(later, open(), [care, closeCare]));
    const result = recordFamilyEvents(later, closed, [{ ...closeCare, fact: factId(99) }]);
    expect(result).toMatchObject({ ok: false, error: { code: "INACTIVE_LINK", fact: factId(99) } });
  });

  it("given a closed observation when a retroactive event arrives then the accepted past stays fixed", () => {
    const closed = value(recordFamilyEvents(later, open(), [care]));
    const result = recordFamilyEvents(later, closed, [link("CARE", 20, 4, 0, 9)]);
    expect(result).toMatchObject({ ok: false, error: { code: "PAST_EVENT" } });
  });

  it("given an archived family when variation has been altered then replay rejects it", () => {
    const family = open();
    const [first, ...others] = family.variation;
    const altered = { ...first, novelty: { ...first?.novelty, origin: 0 } };
    expect(parseVillageFamily({ ...family, variation: [altered, ...others] }, life)).toMatchObject({
      ok: false,
      error: { code: "VARIATION_MISMATCH" },
    });
  });

  it("given intact scores when a receipt is reassigned then replay detects the different address", () => {
    const family = open();
    const first = itemAt(family.variation, 0);
    const receipt = itemAt(family.variation, 1).rhythm.receipt;
    const altered = { ...first, rhythm: { ...first.rhythm, receipt } };
    const variation = [altered, ...family.variation.slice(1)];
    expect(parseVillageFamily({ ...family, variation }, life)).toMatchObject({
      ok: false,
      error: { code: "VARIATION_MISMATCH" },
    });
  });

  it("given a family archive when it claims inherited beliefs then the strict reader refuses it", () => {
    const family = open();
    const [first, ...others] = family.variation;
    const variation = [{ ...first, beliefs: [1] }, ...others];
    expect(parseVillageFamily({ ...family, variation }, life)).toMatchObject({
      ok: false,
      error: { code: "INVALID_FAMILY" },
    });
  });

  it("given a newer version when parsing then the reader refuses the document", () => {
    expect(parseVillageFamily({ ...open(), formatVersion: 2 }, life)).toMatchObject({
      ok: false,
      error: { code: "UNSUPPORTED_FAMILY_VERSION" },
    });
  });

  it("given a third parent when opening then the scenario refuses the extra bond", () => {
    const third = parentOf(4, 0);
    expect(createVillageFamily(life, { key, ancestry: [...ancestry, third] })).toMatchObject({
      ok: false,
      error: { code: "TOO_MANY_PARENTS", bond: third },
    });
  });

  it("given one parent when drawing then the missing contribution stays neutral", () => {
    const family = value(createVillageFamily(life, { key, ancestry: [parentOf(2, 0)] }));
    const child = itemAt(family.variation, 0).rhythm;
    const parent = itemAt(family.variation, 2).rhythm;
    expect(parent.origin).toBe(5000);
    expect(child.origin).toBe(div(parent.value + 5000, 2));
    expect(child.value).toBe(div(child.origin + child.receipt.outcome, 2));
  });

  it("given a minor when assigning legal parenthood then the fact carries an age failure", () => {
    const underage = link("LEGAL_PARENT", 25, 1, 0);
    expect(recordFamilyEvents(life, open(), [underage])).toMatchObject({
      ok: false,
      error: { code: "IMPOSSIBLE_AGE", fact: underage.fact },
    });
  });

  it("given an archived adoption when checking the reverse legal tie then even historical cycles fail", () => {
    const older = link("ADOPTION", 26, 3, 2);
    const ending = { ...closeCare, fact: factId(27), link: older.fact };
    const history = value(recordFamilyEvents(later, open(), [ending, older]));
    const reverse = link("LEGAL_PARENT", 28, 2, 3, 10);
    expect(recordFamilyEvents(later, history, [reverse])).toMatchObject({
      ok: false,
      error: { code: "FAMILY_CYCLE", fact: reverse.fact },
    });
  });

  it("given an existing housemate when repeating the reverse edge then the relation remains unique", () => {
    const reverse = link("COHABITATION", 30, 0, 4);
    expect(recordFamilyEvents(life, open(), [reverse, shared])).toMatchObject({
      ok: false,
      error: { code: "DUPLICATE_BOND", fact: reverse.fact },
    });
  });

  it("given someone outside the cohort when assigning care then the role is refused", () => {
    expect(recordFamilyEvents(life, open(), [link("CARE", 31, 0, 8)])).toMatchObject({
      ok: false,
      error: { code: "UNKNOWN_RESIDENT" },
    });
  });

  it("given a self link when assigning care then the role is refused", () => {
    expect(recordFamilyEvents(life, open(), [link("CARE", 32, 0, 0)])).toMatchObject({
      ok: false,
      error: { code: "SELF_LINK" },
    });
  });

  it("given a fact already used when assigning another role then the whole batch is refused", () => {
    expect(
      recordFamilyEvents(life, open(), [adoption, { ...care, fact: adoption.fact }]),
    ).toMatchObject({
      ok: false,
      error: { code: "FACT_CONFLICT", fact: adoption.fact },
    });
  });

  it("given a future fact when updating the family then it remains unpublished", () => {
    expect(recordFamilyEvents(life, open(), [closeCare])).toMatchObject({
      ok: false,
      error: { code: "FUTURE_EVENT" },
    });
  });

  it("given a time or person outside the document when inspecting then no view is produced", () => {
    const family = open();
    expect(familyAt(family, residentId(0), instant(-1))).toBeNull();
    expect(familyAt(family, residentId(0), instant(1))).toBeNull();
    expect(familyAt(family, residentId(7), instant(0))).toBeNull();
  });

  it("given the same ids with different births when reopening then the cohort mismatch is reported", () => {
    const other = createLife(lifeFixture([{ kind: "EXACT", instant: instant(0) }]), instant(0));
    const changed = createLife(lifeFixture([{ kind: "EXACT", instant: instant(-1) }]), instant(0));
    const family = value(createVillageFamily(other, { key, ancestry: [] }));
    expect(parseVillageFamily(family, changed)).toMatchObject({
      ok: false,
      error: { code: "COHORT_MISMATCH" },
    });
  });

  it("given a reordered log when reopening then the archived order is refused", () => {
    const family = value(recordFamilyEvents(life, open(), [adoption, care]));
    expect(parseVillageFamily({ ...family, events: [care, adoption] }, life)).toMatchObject({
      ok: false,
      error: { code: "PAST_EVENT" },
    });
  });

  it("given a seed containing a skill when opening then its inherited outcome is refused", () => {
    const seed = { key, ancestry, skill: 9999 };
    expect(createVillageFamily(life, seed)).toMatchObject({
      ok: false,
      error: { code: "INVALID_FAMILY" },
    });
  });
});
