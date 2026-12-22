import { describe, it, expect } from "vitest";
import { residentId } from "../../test/support/village-archive.ts";
import { value } from "../../test/support/village.ts";
import {
  AFTER,
  AVERSION,
  DELAYS,
  DRAW,
  FEED,
  JEWEL,
  MISSION,
  POLICY,
  TOLERANCE,
  TRIALS,
  WAITING,
  corruptMass,
  riskScene,
  widePanel,
} from "../../test/support/village-risk.ts";
import { hashState } from "../session/hash.ts";
import { assessVillageRisk, proposeVillageAction } from "./risk.ts";
import { fallbackUnit } from "./risk-choice.ts";

function read(context: ReturnType<typeof riskScene>, request: unknown = POLICY) {
  return value(assessVillageRisk(context, request));
}

describe("perceived risk and personal stakes (MEN-04)", () => {
  it("given the R07 gamble when loss policies and courage vary then probability stays fixed and each loss is charged once", () => {
    const context = riskScene();
    const control = read(context).options[1];
    const low = read(context, TOLERANCE).options[1];
    const high = read(context, { ...TOLERANCE, courage: 10000 }).options[1];
    const loss = read(context, AVERSION).options[1];
    expect(control).toMatchObject({ expected: 2, downside: 4, penalty: 0, utility: 2 });
    expect(low).toMatchObject({ penalty: 3, utility: -1, outcomes: control?.outcomes });
    expect(high).toMatchObject({ penalty: 0, utility: 2, outcomes: control?.outcomes });
    expect(loss).toMatchObject({ penalty: 4, utility: -2, outcomes: control?.outcomes });
    expect(
      assessVillageRisk(context, { ...AVERSION, variant: { ...AVERSION.variant, rho: 10000 } }),
    ).toEqual({ ok: false, error: { code: "INVALID_RISK" } });
  });

  it("given a sure gain and an equal mean gamble when tolerance falls then only the adverse outcome bears a penalty", () => {
    const context = riskScene({ equal: true });
    const result = read(context, TOLERANCE);
    expect(result.options[0]).toMatchObject({ expected: 2, downside: 0, utility: 2 });
    expect(result.options[1]).toMatchObject({ expected: 2, downside: 4, utility: -1 });
  });

  it("given a child and a valued possession when taking a mission could feed the child then the same benefit cannot buy a second advantage", () => {
    const context = riskScene();
    const supported = read(context, { ...POLICY, stakes: [FEED] });
    const both = read(context, { ...POLICY, stakes: [FEED, JEWEL] });
    expect(read(context).best).toEqual({ source: "TASK", id: 10 });
    expect(supported.best).toEqual(MISSION);
    expect(supported.options[1]).toMatchObject({ expected: 8, downside: 4 });
    expect(both.options[1]).toMatchObject({
      expected: 4,
      downside: 8,
      outcomes: [
        { value: -20, stakes: [{ weight: 5000, points: -10 }] },
        { value: 20, stakes: [{ weight: 2500, points: 10 }] },
      ],
    });
    expect(read(context, { ...POLICY, stakes: [JEWEL, FEED, FEED] })).toStrictEqual(both);
    expect(
      assessVillageRisk(context, { ...POLICY, stakes: [FEED, { ...FEED, change: 41 }] }).ok,
    ).toBe(false);
  });

  it("given three direct tries when recall expands then the estimate uses more evidence without learning from confidence or hidden trials", () => {
    const context = riskScene({ trials: TRIALS, reports: 2 });
    const full = read(context);
    const recent = read(context, { ...POLICY, intelligence: 0 });
    expect(full.options[1]).toMatchObject({
      estimate: { prior: 4000, probability: 6000, successes: 2, attempts: [12, 11, 10] },
      expected: 2,
    });
    expect(recent.options[1]).toMatchObject({
      estimate: { probability: 3333, successes: 0, attempts: [12] },
    });
    expect(read(context, { ...POLICY, selfConfidence: 10000 })).toStrictEqual({
      ...full,
      selfConfidence: 10000,
    });
    expect(read(riskScene({ trials: [...TRIALS, ...AFTER], reports: 2 }))).toStrictEqual(full);
  });

  it("given likely loss from waiting when urgency increases then only the extra pressure changes the cost of inaction", () => {
    const context = riskScene({ trials: DELAYS });
    const request = { ...POLICY, waiting: WAITING };
    const expected = read(context, request);
    const pressured = read(context, { ...request, pressure: 10000 });
    expect(expected.options.at(-1)).toMatchObject({
      source: "WAIT",
      estimate: { probability: 2000 },
      expected: -8,
      utility: -8,
    });
    expect(pressured.options.at(-1)).toMatchObject({
      expected: -8,
      pressureCost: 10,
      utility: -18,
    });
    expect(pressured.options[1]?.utility).toBe(expected.options[1]?.utility);
  });

  it("given a bodily emergency when stress and paralysis peak then refused work has no mass and waiting is the sole draw", () => {
    const context = riskScene({ urgent: true, stress: 10000, delay: 300 });
    const result = value(
      proposeVillageAction(
        context,
        { ...POLICY, stakes: [FEED], impulsivity: 10000, pressure: 10000, paralysis: 10000 },
        DRAW,
      ),
    );
    expect(result.selected).toEqual({ source: "WAIT", id: 0 });
    expect(result.panel.options[1]).toMatchObject({
      reason: "URGENT",
      group: null,
      weight: 0,
      utility: null,
    });
    expect(result.panel.options.at(-1)).toMatchObject({
      utility: -310,
      weight: result.receipt.mass,
    });
    expect(result.receipt.mass).toBeGreaterThan(0);
    expect(result.receipt.mass).toBeLessThanOrEqual(2147483648);
  });

  it("given three eligible effects when impulsivity rises then dispersion changes without changing utility or admissibility", () => {
    const context = riskScene();
    const cold = read(context);
    const hot = read(context, { ...POLICY, impulsivity: 10000 });
    expect(cold.temperature).toBe(1);
    expect(hot.temperature).toBe(16);
    expect(hot.options[1]?.weight).toBeGreaterThan(cold.options[1]?.weight ?? 0);
    expect(hot.options[1]?.utility).toBe(cold.options[1]?.utility);
    expect(hot.best).toEqual(cold.best);
  });

  it("given a second mission beyond the stressed budget when its only potential gain is contingent then the baseline survives", () => {
    const context = riskScene({ count: 2, duplicate: true, stress: 10000 });
    const result = read(context, { ...POLICY, stakes: [{ ...FEED, id: 21, step: 27 }] });
    expect(result.options[2]).toMatchObject({ id: 21, expected: 0, utility: 0, reason: null });
    expect(result.options[2]?.weight).toBeGreaterThan(0);
  });

  it("given repeated variants when reordering or reopening then each effect gets one chance and the forecast stays disposable", () => {
    const context = riskScene({ count: 2, duplicate: true });
    const before = hashState(context);
    const first = value(proposeVillageAction(context, POLICY, DRAW));
    const single = value(proposeVillageAction(riskScene(), POLICY, DRAW));
    const reversed = {
      ...context,
      outlook: { ...context.outlook, options: [...context.outlook.options].reverse() },
    };
    expect(first.receipt).toEqual(single.receipt);
    expect(first.panel.options[1]?.group).toBe(first.panel.options[2]?.group);
    expect(first.receipt.address).toMatchObject({
      domain: "DIRECT_CHOICE",
      purpose: 84,
      entity: 0,
      cause: 17,
      position: 0,
    });
    expect(first.panel).toStrictEqual(read(context));
    expect(
      value(proposeVillageAction(reversed, JSON.parse(JSON.stringify(POLICY)) as unknown, DRAW)),
    ).toStrictEqual(first);
    expect(hashState(context)).toBe(before);
  });

  it("given unbounded leisure offers when more than 214748 maxima tie then the scale fits one village draw", () => {
    expect(fallbackUnit(33)).toBe(10000);
    expect(fallbackUnit(214749) * 214749).toBeLessThanOrEqual(2147483648);
    expect(fallbackUnit(214749)).toBeGreaterThan(0);
  });

  it("given thirty three distinct options when the table limit is exceeded then the last task can still win", () => {
    const { context, request } = widePanel();
    const choice = value(proposeVillageAction(context, request, DRAW));
    expect(choice.panel.overflow).toBe(1);
    expect(choice.panel.groups).toHaveLength(33);
    expect(choice.selected).toEqual({ source: "TASK", id: 50 });
  });

  it("given malformed or unrelated material when deciding then no partial choice escapes", () => {
    const context = riskScene();
    const foreign = { ...context, values: { ...context.values, resident: residentId(1) } };
    const missing = { ...FEED, target: { kind: "PERSON", id: 99 } };
    expect(assessVillageRisk(foreign, POLICY)).toEqual({
      ok: false,
      error: { code: "INVALID_VIEW" },
    });
    expect(assessVillageRisk(context, { ...POLICY, stakes: [missing] }).ok).toBe(false);
    expect(proposeVillageAction(corruptMass(), POLICY, DRAW)).toEqual({
      ok: false,
      error: { code: "INVALID_VIEW" },
    });
    expect(proposeVillageAction(context, POLICY, { ...DRAW, cause: 16777216 })).toEqual({
      ok: false,
      error: { code: "INVALID_DRAW" },
    });
  });
});
