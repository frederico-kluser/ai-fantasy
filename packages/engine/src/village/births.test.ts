import { describe, expect, it } from "vitest";

import {
  DUE,
  LOSS,
  MID,
  MOVE,
  OPPORTUNITY,
  birthContext,
  birthPlan,
  wrongSponsor,
} from "../../test/support/village-births.ts";
import { factId, residentId } from "../../test/support/village-foundation.ts";
import { instant, value } from "../../test/support/village.ts";
import { hashState } from "../session/hash.ts";
import {
  advanceVillageBirths,
  checkpointVillageBirths,
  createVillageBirths,
  restoreVillageBirths,
} from "./births.ts";
import { familyAt, parseVillageFamily } from "./family.ts";
import { checkVillageFoundation } from "./foundation.ts";
import { checkVillageHousing } from "./housing.ts";
import { activeOccupancyOf } from "./housing-occupancy.ts";
import { checkVillageLifeState } from "./life.ts";

const plan = { ...birthPlan(), moves: [MOVE], losses: [LOSS] };
const child = residentId(8);

describe("births and dependent care (VID-05)", () => {
  it("given a move during pregnancy when the child arrives then one identity joins the destination home", () => {
    const context = birthContext();
    const before = hashState(context);
    const initial = value(createVillageBirths(context, plan));
    const moved = value(advanceVillageBirths(initial, MID));
    const end = value(advanceVillageBirths(moved, DUE));
    expect(initial.cases).toMatchObject([{ caseId: 20, phase: "EARLY", household: 0, dueAt: DUE }]);
    expect(moved.cases).toMatchObject([{ caseId: 20, phase: "LATE", household: 1, dueAt: DUE }]);
    expect(end.cases).toMatchObject([{ caseId: 20, phase: "BORN", finishedAt: DUE }]);
    expect(end.births).toMatchObject([
      {
        caseId: 20,
        at: DUE,
        carrier: 0,
        resident: 8,
        household: 1,
        ordinal: 2,
        housing: "SETTLED",
      },
    ]);
    expect(end.foundation.identities.residents).toHaveLength(9);
    expect(end.foundation.identities.residents[8]).toMatchObject({
      id: 8,
      bornAt: DUE,
      family: 1,
      childOrdinal: 2,
      createdBy: end.births[0]?.fact,
    });
    expect(activeOccupancyOf(end.housing, child, instant(DUE))?.place).toBe(1);
    expect(activeOccupancyOf(end.housing, child, instant(DUE - 1))).toBeUndefined();
    expect(checkVillageFoundation(end.foundation).ok).toBe(true);
    expect(checkVillageHousing(end.foundation, end.housing).ok).toBe(true);
    expect(hashState(context)).toBe(before);
  });

  it("given an earlier family when a child joins then only the current cohort can see that child", () => {
    const context = birthContext();
    const end = value(advanceVillageBirths(value(createVillageBirths(context, plan)), DUE));
    expect(checkVillageLifeState(end.life).ok).toBe(true);
    expect(end.life.residents[8]).toMatchObject({
      birth: { certainty: "EXACT", instant: DUE },
      position: { stage: "INFANT", care: "FULL" },
    });
    expect(parseVillageFamily(end.family, end.life).ok).toBe(true);
    expect(end.family.variation.slice(0, 8)).toEqual(context.family.variation);
    expect(familyAt(end.family, residentId(6), instant(0))?.caregivers).toEqual([5]);
    expect(familyAt(end.family, child, instant(DUE - 1))).toBeNull();
    expect(familyAt(end.family, residentId(0), instant(DUE - 1))?.children).toEqual([2]);
    expect(familyAt(end.family, child, instant(DUE))).toMatchObject({
      parents: [0],
      caregivers: [1],
    });
  });

  it("given two support stages when the only caregiver is lost then the child retains an explicit unmet demand", () => {
    const initial = value(createVillageBirths(birthContext(), plan));
    const mid = value(advanceVillageBirths(initial, MID));
    const born = value(advanceVillageBirths(mid, DUE));
    const after = value(advanceVillageBirths(born, DUE + 1));
    expect(initial.support).toContainEqual({
      dependent: 0,
      required: 40,
      caregivers: [1],
      unassigned: 0,
    });
    expect(mid.support).toContainEqual({
      dependent: 0,
      required: 80,
      caregivers: [1],
      unassigned: 0,
    });
    expect(born.support).toContainEqual({
      dependent: 8,
      required: 80,
      caregivers: [1],
      unassigned: 0,
    });
    expect(after.support).toContainEqual({
      dependent: 8,
      required: 80,
      caregivers: [],
      unassigned: 80,
    });
    expect(familyAt(after.family, child, instant(DUE))?.caregivers).toEqual([1]);
    expect(familyAt(after.family, child, instant(DUE + 1))?.caregivers).toEqual([]);
    expect(after.losses).toEqual([LOSS]);
    expect(after.births).toEqual(born.births);
  });

  it("given saved cuts around the due instant when replayed then no second child or increment appears", () => {
    const context = birthContext();
    const first = value(createVillageBirths(context, plan));
    const before = value(advanceVillageBirths(first, DUE - 1));
    const resumed = value(
      restoreVillageBirths(context, JSON.parse(JSON.stringify(checkpointVillageBirths(before)))),
    );
    const born = value(advanceVillageBirths(resumed, DUE));
    const again = value(restoreVillageBirths(context, checkpointVillageBirths(born)));
    const final = value(advanceVillageBirths(again, DUE + 1));
    expect(before.births).toEqual([]);
    expect(again).toStrictEqual(born);
    expect(value(advanceVillageBirths(again, DUE))).toStrictEqual(born);
    expect(final.births).toHaveLength(1);
    expect(final.life.residents).toHaveLength(9);
    expect(hashState(final)).toBe(hashState(value(advanceVillageBirths(first, DUE + 1))));
    expect(value(restoreVillageBirths(context, checkpointVillageBirths(final)))).toStrictEqual(
      final,
    );
  });

  it("given a full destination and no designated caregiver when a child arrives then both gaps remain visible", () => {
    const opening = birthPlan({ ...OPPORTUNITY, parents: [], caregivers: [] });
    const start = value(createVillageBirths(birthContext(5), { ...opening, moves: [MOVE] }));
    const end = value(advanceVillageBirths(start, DUE));
    expect(start.support).toContainEqual({
      dependent: 0,
      required: 40,
      caregivers: [],
      unassigned: 40,
    });
    expect(end.births).toMatchObject([{ resident: 8, household: 1, housing: "FULL" }]);
    expect(activeOccupancyOf(end.housing, child, instant(DUE))).toBeUndefined();
    expect(familyAt(end.family, child, instant(DUE))).toMatchObject({
      parents: [],
      caregivers: [],
    });
    expect(end.support).toContainEqual({
      dependent: 8,
      required: 80,
      caregivers: [],
      unassigned: 80,
    });
  });

  it("given the loss of one of two carers at birth when changes coincide then only a surviving carer takes the role", () => {
    const opening = birthPlan({ ...OPPORTUNITY, parents: [1, 0], caregivers: [5, 1] });
    const start = value(
      createVillageBirths(birthContext(), {
        ...opening,
        losses: [{ ...LOSS, at: DUE }],
        moves: [{ ...MOVE, at: DUE }],
      }),
    );
    const end = value(advanceVillageBirths(start, DUE));
    expect(end.births).toMatchObject([{ household: 1, housing: "SETTLED" }]);
    expect(familyAt(end.family, child, instant(DUE))).toMatchObject({
      parents: [0, 1],
      caregivers: [5],
    });
    expect(end.support).toContainEqual({
      dependent: 8,
      required: 80,
      caregivers: [5],
      unassigned: 0,
    });
  });

  it("given a lost carrier when the due instant passes then the interrupted case cannot create an identity", () => {
    const raw = { ...birthPlan(), losses: [{ ...LOSS, at: MID, resident: 0 }] };
    const start = value(createVillageBirths(birthContext(), raw));
    const end = value(advanceVillageBirths(start, DUE));
    expect(end.cases).toMatchObject([{ phase: "INTERRUPTED", finishedAt: MID }]);
    expect(end.births).toEqual([]);
    expect(end.life.residents).toHaveLength(8);
  });

  it("given a terminal receipt and birth at the same second when closing then the carrier's loss wins", () => {
    const start = value(
      createVillageBirths(birthContext(), {
        ...birthPlan(),
        losses: [{ ...LOSS, at: DUE, resident: 0 }],
      }),
    );
    const end = value(advanceVillageBirths(start, DUE));
    expect(end.cases).toMatchObject([{ phase: "INTERRUPTED", finishedAt: DUE }]);
    expect(end.births).toEqual([]);
    expect(end.life.residents).toHaveLength(8);
  });

  it("given a lost carer when reloading before their planned move then the deceased cannot act", () => {
    const context = birthContext();
    const delayed = { ...MOVE, at: DUE + 2, resident: 1 };
    const initial = value(createVillageBirths(context, { ...plan, moves: [delayed] }));
    const prior = value(advanceVillageBirths(initial, DUE + 1));
    const restored = value(restoreVillageBirths(context, checkpointVillageBirths(prior)));
    expect(advanceVillageBirths(restored, DUE + 2)).toMatchObject({
      ok: false,
      error: { code: "INACTIVE_RESIDENT" },
    });
    expect(restored).toStrictEqual(prior);
  });

  it("given a previous terminal receipt when opening the next plan then the lost carer remains ineligible", () => {
    const prior = value(createVillageBirths(birthContext(), plan));
    const closed = value(advanceVillageBirths(prior, DUE + 1));
    const next = birthPlan({ ...OPPORTUNITY, carrier: 1, fact: 40, at: DUE + 1 });
    const opened = value(createVillageBirths(closed, next));
    expect(opened.losses).toEqual([LOSS]);
    expect(opened.cases).toMatchObject([{ phase: "INELIGIBLE", decisions: [] }]);
    expect(value(advanceVillageBirths(opened, DUE * 2 + 1)).births).toEqual([]);
  });

  it("given an earlier death with a still active care link when opening then the books cannot be mixed", () => {
    const context = {
      ...birthContext(),
      losses: [{ fact: factId(22), at: instant(0), resident: residentId(5) }],
    };
    expect(createVillageBirths(context, birthPlan())).toMatchObject({
      ok: false,
      error: { code: "INVALID_BIRTH_CONTEXT" },
    });
  });

  it("given a directed outcome without birth when it settles then no resident is created", () => {
    const raw = birthPlan({ ...OPPORTUNITY, outcome: "NO_BIRTH" });
    const end = value(advanceVillageBirths(value(createVillageBirths(birthContext(), raw)), DUE));
    expect(end.cases).toMatchObject([{ phase: "NO_BIRTH", finishedAt: DUE, decisions: [] }]);
    expect(end.births).toEqual([]);
    expect(end.life.residents).toHaveLength(8);
  });

  it("given an ineligible stage when an opportunity is forced then it still cannot open", () => {
    const raw = birthPlan({ ...OPPORTUNITY, carrier: 2 });
    const initial = value(createVillageBirths(birthContext(), raw));
    expect(initial.cases).toMatchObject([{ phase: "INELIGIBLE", decisions: [] }]);
    expect(value(advanceVillageBirths(initial, DUE)).births).toEqual([]);
  });

  it("given natural opportunities in different contexts when checked then the same address uses distinct thresholds", () => {
    const opportunity = {
      fact: 20,
      at: 0,
      carrier: 0,
      parents: [],
      caregivers: [],
      mode: "NATURAL",
    };
    const steady = birthPlan({ ...opportunity, context: "STEADY" });
    const strained = birthPlan({ ...opportunity, context: "STRAINED" });
    const first = value(createVillageBirths(birthContext(), steady));
    const other = value(createVillageBirths(birthContext(), strained));
    expect(first.cases[0]?.decisions[0]?.threshold).toBe(5000);
    expect(other.cases[0]?.decisions[0]?.threshold).toBe(2500);
    expect(first.cases[0]?.decisions[0]?.receipt).toEqual(other.cases[0]?.decisions[0]?.receipt);
    const split = value(advanceVillageBirths(value(advanceVillageBirths(first, MID)), DUE));
    expect(value(advanceVillageBirths(first, DUE))).toStrictEqual(split);
  });

  it("given a move without permission when advancing then the whole operation is refused", () => {
    const start = value(
      createVillageBirths(birthContext(), { ...plan, moves: [{ ...MOVE, to: 2 }] }),
    );
    const before = hashState(start);
    expect(advanceVillageBirths(start, DUE)).toMatchObject({
      ok: false,
      error: { code: "MOVE_NOT_AUTHORIZED" },
    });
    expect(hashState(start)).toBe(before);
  });

  it("given a changed checkpoint when restored then neither the old hash nor an extra field is accepted", () => {
    const context = birthContext();
    const state = value(createVillageBirths(context, plan));
    const saved = checkpointVillageBirths(state);
    expect(restoreVillageBirths(context, { ...saved, at: DUE }).ok).toBe(false);
    expect(restoreVillageBirths(context, { ...saved, births: [{}] }).ok).toBe(false);
    expect(advanceVillageBirths(state, -1).ok).toBe(false);
  });

  it("given a forged housing or family link before birth when validating then the cohort rejects it", () => {
    const initial = value(createVillageBirths(birthContext(), plan));
    const { family, life, foundation, housing } = value(advanceVillageBirths(initial, DUE));
    const falseLink = {
      kind: "CARE",
      at: instant(0),
      source: residentId(0),
      target: child,
      fact: factId(17),
    };
    const events = [...family.events, falseLink].sort((a, b) => a.at - b.at);
    expect(parseVillageFamily({ ...family, events }, life).ok).toBe(false);
    expect(checkVillageHousing(foundation, wrongSponsor(housing)).ok).toBe(false);
  });

  it("given two simultaneous births in one home when order reverses then one vacancy serves two distinct records once", () => {
    const context = birthContext();
    const other = { ...OPPORTUNITY, carrier: 1, parents: [1], caregivers: [5], fact: 21 };
    const a = { ...birthPlan(), opportunities: [other, OPPORTUNITY] };
    const b = { ...birthPlan(), opportunities: [OPPORTUNITY, other] };
    const first = value(advanceVillageBirths(value(createVillageBirths(context, a)), DUE));
    const second = value(advanceVillageBirths(value(createVillageBirths(context, b)), DUE));
    expect(first.births).toMatchObject([
      { caseId: 20, resident: 8, ordinal: 2, housing: "SETTLED" },
      { caseId: 21, resident: 9, ordinal: 3, housing: "FULL" },
    ]);
    expect(first.life.residents).toHaveLength(10);
    expect(second).toStrictEqual(first);
  });

  it("given a completed case when its fact is reused at a later date then a second identity cannot be issued", () => {
    const initial = value(createVillageBirths(birthContext(), birthPlan()));
    const completed = value(advanceVillageBirths(initial, DUE));
    const replay = birthPlan({ ...OPPORTUNITY, at: DUE + 1 });
    expect(createVillageBirths(completed, replay)).toMatchObject({
      ok: false,
      error: { code: "FACT_CONFLICT" },
    });
  });

  it.each([
    birthPlan({ ...OPPORTUNITY, caregivers: [99] }),
    birthPlan({ ...OPPORTUNITY, parents: [99] }),
    birthPlan({ ...OPPORTUNITY, fact: 15 }),
    { ...birthPlan(), losses: [{ ...LOSS, resident: 99 }] },
    { ...birthPlan(), opportunities: [OPPORTUNITY, OPPORTUNITY] },
    { ...birthPlan(), opportunities: [OPPORTUNITY, { ...OPPORTUNITY, fact: 23 }] },
    { ...birthPlan(), formatVersion: 2 },
  ])("given invalid request %# when opening then it cannot mutate the household", (raw) => {
    const context = birthContext();
    const before = hashState(context);
    expect(createVillageBirths(context, raw).ok).toBe(false);
    expect(hashState(context)).toBe(before);
  });
});
