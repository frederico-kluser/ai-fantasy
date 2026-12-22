import { describe, expect, it } from "vitest";
import { value } from "../../test/support/village.ts";
import {
  ACCESS,
  CLASS,
  INPUT,
  JOB,
  LATER,
  NOW,
  ORDER,
  TRAINING,
  contested,
  leakedReview,
  manyPlans,
  news,
  poll,
  scene,
  threeCues,
} from "../../test/support/village-outcomes.ts";
import { hashState } from "../session/hash.ts";
import { projectVillageOutcomes } from "./outcomes.ts";

function forecast(ctx: ReturnType<typeof scene>["context"], request: unknown = INPUT) {
  return value(projectVillageOutcomes(ctx, request));
}

describe("bounded personal outcomes (MEN-03)", () => {
  it("given three favorable reports out of five when studying unlocks an order then both responses give the enumerated value", () => {
    const { context } = scene();
    const result = forecast(context);
    expect(result.baseline).toEqual({ source: "TASK", id: 10, value: 3 });
    expect(result.best).toEqual({ source: "TASK", id: 20, value: 4 });
    expect(result.options).toMatchObject([
      { source: "TASK", id: 10, score: 3, weight: 4, expected: 3, stop: "BASELINE" },
      {
        source: "TASK",
        id: 20,
        score: 0,
        weight: 1,
        expected: 4,
        stop: "COMPLETE",
        outcomes: [
          { probability: 4000, value: -2, step: 2, reason: "REFUSED" },
          { probability: 6000, value: 8, step: 2, reason: "SUCCESS" },
        ],
      },
      { source: "WAIT", score: 0, weight: 1, expected: 0 },
    ]);
    expect(result.options[1]?.expectations).toMatchObject([
      {
        step: 2,
        proposition: 7,
        version: 1,
        probability: 6000,
        basis: "FREQUENCY",
        supports: 3,
        total: 5,
      },
    ]);
    expect(result.cost).toMatchObject({
      plans: 2,
      beliefs: 0,
      responses: 3,
      used: 6,
      remaining: 58,
    });
  });

  it("given fewer favorable reports when considering the identical offer then the immediate job becomes preferable", () => {
    const result = forecast(scene(poll(2)).context);
    expect(result.options[1]?.expected).toBe(2);
    expect(result.best).toEqual(result.baseline);
  });

  it("given two workplaces that differ by a private report when the observer has no clue yet then even the full outlook is identical", () => {
    const a = scene(news(1));
    const b = scene(news(2));
    const request = { ...INPUT, plans: [JOB], detail: true };
    const before = forecast(a.context, request);
    expect(hashState(a.data)).not.toBe(hashState(b.data));
    expect(before).toStrictEqual(forecast(b.context, request));
    expect(before).toStrictEqual(forecast(scene(news(2, false)).context, request));
    expect(before.options[0]?.expectations).toMatchObject([
      { probability: 10000, acceptedVersion: 1 },
    ]);
  });

  it("given a job believed open when a new receipt contradicts the forecast then the personal error is dated to delivery", () => {
    const before = forecast(scene(news(2)).context, { ...INPUT, plans: [JOB] });
    const after = scene(news(2), { at: LATER });
    const current = value(
      projectVillageOutcomes(
        { ...after.context, prior: before },
        { ...INPUT, at: LATER, plans: [JOB] },
      ),
    );
    expect(current.errors).toEqual([
      { source: "TASK", id: 10, step: 3, proposition: 7, expected: 1, observed: 2, at: LATER },
    ]);
    expect(current.options[0]).toMatchObject({ expected: 0, stop: "RISK" });
    const same = scene(news(1), { at: LATER });
    expect(
      value(
        projectVillageOutcomes(
          { ...same.context, prior: before },
          { ...INPUT, at: LATER, plans: [JOB] },
        ),
      ).errors,
    ).toEqual([]);
  });

  it("given a tie before a contradictory version wins when a new clue arrives then do not backdate the error to the earlier doubt", () => {
    const data = contested();
    const prior = forecast(scene(data).context, { ...INPUT, plans: [JOB] });
    const middle = scene(data, { at: NOW + 20 }).context;
    const end = scene(data, { at: LATER }).context;
    expect(
      value(projectVillageOutcomes({ ...middle, prior }, { ...INPUT, at: NOW + 20, plans: [JOB] }))
        .errors,
    ).toEqual([]);
    expect(
      value(projectVillageOutcomes({ ...end, prior }, { ...INPUT, at: LATER, plans: [JOB] }))
        .errors,
    ).toMatchObject([{ expected: 1, observed: 2, at: LATER }]);
  });

  it("given a personal reader carrying a future receipt when its cut appears valid then reject the leaking evidence", () => {
    expect(projectVillageOutcomes(leakedReview(), INPUT)).toMatchObject({
      ok: false,
      error: { code: "INVALID_VIEW" },
    });
  });

  it("given two independent approvals when both have uncertain responses then all three terminal masses and gains count once", () => {
    const { context } = scene(threeCues());
    const first = { ...CLASS, gain: 2, gate: { ...ACCESS, path: [1] } };
    const second = { ...ORDER, gate: { ...ACCESS, proposition: 8, path: [1] } };
    const result = forecast(context, {
      ...INPUT,
      plans: [{ ...TRAINING, steps: [first, second] }],
    });
    expect(result.options[1]).toMatchObject({
      expected: 2,
      outcomes: [
        { probability: 6100, value: 0 },
        { probability: 2379, value: 2 },
        { probability: 1521, value: 12 },
      ],
    });
  });

  it("given an accepted warning when the first response prevents travel then no later gain or hypothesis is evaluated", () => {
    const { context } = scene(poll(0));
    const first = { ...CLASS, gate: { ...ACCESS, loss: -5 } };
    const request = { ...INPUT, plans: [{ ...TRAINING, steps: [first, ORDER] }] };
    const result = forecast(context, request);
    expect(result.options[1]).toMatchObject({
      expected: -5,
      stop: "RISK",
      outcomes: [{ step: 1, reason: "REFUSED", probability: 10000, value: -5 }],
    });
    expect(result.cost).toMatchObject({ plans: 1, responses: 2, used: 4, discarded: 0 });
  });

  it("given a conditional second response when the sixth node is unavailable then no optimistic prefix survives", () => {
    const { context } = scene();
    const result = forecast(context, { ...INPUT, limit: 5 });
    expect(result.cost).toMatchObject({
      used: 5,
      remaining: 0,
      discarded: 1,
      plans: 2,
      responses: 2,
    });
    expect(result.best).toEqual(result.baseline);
    expect(result.options[1]).toMatchObject({
      expected: 0,
      stop: "BUDGET",
      outcomes: [],
      expectations: [],
    });
    expect(forecast(context, { ...INPUT, limit: 6 }).best.value).toBe(4);
  });

  it("given a nested interlocutor hypothesis when projecting an answer then one clock counts the action, both minds and both replies", () => {
    const { context } = scene();
    const gate = { ...ACCESS, path: [1, 0] };
    const request = { ...INPUT, plans: [{ ...TRAINING, steps: [{ ...CLASS, gain: 100, gate }] }] };
    const result = forecast(context, request);
    expect(result.cost).toMatchObject({ used: 6, plans: 1, beliefs: 2, responses: 2 });
    expect(result.options[1]).toMatchObject({
      expected: 29,
      expectations: [{ basis: "MIND", probability: 2925 }],
    });
    const partial = forecast(context, { ...request, limit: 5 });
    expect(partial.options[1]).toMatchObject({ stop: "BUDGET", outcomes: [], expectations: [] });
    expect(partial.cost).toMatchObject({ used: 5, beliefs: 2, plans: 1, responses: 1 });
  });

  it("given reports whose tellers have forgotten identifying details when asking about a named source then the old clue no longer suffices", () => {
    const { context } = scene(poll(3, 100));
    const gate = { ...ACCESS, path: [1] };
    const request = { ...INPUT, plans: [{ ...TRAINING, steps: [{ ...CLASS, gate }] }] };
    const result = forecast(context, request);
    expect(result.options[1]).toMatchObject({ stop: "NO_CUE", expected: 0, expectations: [] });
  });

  it("given a cycle or an unsupported source when attributing a belief then the blocked proposal keeps its own immediate score", () => {
    const { context } = scene();
    const cycle = { ...CLASS, gate: { ...ACCESS, path: [1, 0, 1] } };
    const unknown = { ...CLASS, gate: { ...ACCESS, path: [9] } };
    const result = forecast(context, {
      ...INPUT,
      plans: [
        { ...TRAINING, steps: [cycle] },
        { ...JOB, steps: [unknown] },
      ],
    });
    expect(result.options).toMatchObject([
      { expected: 3, stop: "NO_CUE" },
      { expected: 0, stop: "CYCLE" },
      { source: "WAIT" },
    ]);
    expect(result.cost).toMatchObject({
      beliefs: 4,
      plans: 2,
      responses: 0,
      used: 7,
      discarded: 2,
    });
  });

  it("given five recipes at maximum depth when a sixth competes then the root and all probes fit in only 64 nodes", () => {
    const { context } = scene(threeCues(), { count: 5 });
    const result = forecast(context, { ...INPUT, plans: manyPlans() });
    expect(result.cost).toMatchObject({
      limit: 64,
      used: 64,
      remaining: 0,
      plans: 13,
      beliefs: 26,
      responses: 24,
      discarded: 1,
    });
    expect(result.options[4]).toMatchObject({ stop: "BUDGET" });
    expect(result.options[5]).toMatchObject({ stop: "WIDTH", expected: 0 });
    expect(result.options.at(-1)).toMatchObject({ source: "WAIT", expected: 0 });
  });

  it("given high stress or low importance when reducing depth then the opportunity set and fallback are retained", () => {
    const { context } = scene();
    const tense = forecast(context, { ...INPUT, stress: 8000 });
    const minor = forecast(context, { ...INPUT, importance: 2000 });
    expect(tense.options).toStrictEqual(minor.options);
    expect(tense.limits).toEqual({ depth: 1, width: 2, limit: 16 });
    expect(tense.options[1]).toMatchObject({ stop: "DEPTH", expected: 0 });
    expect(tense.options).toHaveLength(context.agenda.options.length);
    expect(tense.best).toEqual(tense.baseline);
  });

  it("given an impossible later deadline when contemplating the whole chain then the partial proposal cannot displace the baseline", () => {
    const { context } = scene(poll(), { due: NOW + 600 });
    const result = forecast(context);
    expect(result.options[1]).toMatchObject({ stop: "TIME", outcomes: [], expected: 1000 });
    expect(result.best).toEqual(result.baseline);
  });

  it("given a bodily emergency when a recipe refers to an unavailable task then it cannot reinstate that opportunity", () => {
    const { context } = scene(poll(), { urgent: true, delay: 300 });
    const result = forecast(context);
    expect(result.options[1]).toMatchObject({
      stop: "INELIGIBLE",
      expected: null,
      reason: "URGENT",
      weight: 0,
    });
    expect(result.best).toMatchObject({ source: "NEED" });
    expect(result.options.at(-1)).toMatchObject({ source: "WAIT", expected: -300 });
    expect(result.cost.used).toBe(1);
  });

  it("given diagnostic expansion and reversed input when reopening then the same decision and real states survive", () => {
    const { context, data, home } = scene();
    const before = hashState({ data, home, agenda: context.agenda });
    const plain = forecast(context, { ...INPUT, plans: [JOB, TRAINING] });
    const detailed = forecast(
      context,
      JSON.parse(JSON.stringify({ ...INPUT, detail: true, plans: [TRAINING, JOB] })),
    );
    expect(detailed.trace.length).toBeGreaterThan(0);
    expect({ ...detailed, trace: [] }).toStrictEqual(plain);
    expect(hashState({ data, home, agenda: context.agenda })).toBe(before);
    expect(context.agenda.reservedSeconds).toBe(0);
  });

  it("given a repeated hypothesis when a later step asks the same question then avoid counting the same clue twice", () => {
    const { context } = scene();
    const result = forecast(context, {
      ...INPUT,
      plans: [
        {
          ...TRAINING,
          steps: [
            { ...ORDER, seconds: 120 },
            { ...ORDER, id: 5 },
          ],
        },
      ],
    });
    expect(result.options[1]).toMatchObject({ stop: "CYCLE", outcomes: [], expectations: [] });
    expect(result.cost.discarded).toBe(1);
  });

  it("given a foreign agenda, claim reader or earlier cut when projecting then reject the mixed view", () => {
    const { context } = scene();
    const other = { ...context.formation, resident: 1 as typeof context.formation.resident };
    const mismatch = { ...context, formation: other };
    const old = forecast(context);
    const claims = { read: () => context.claims.read({ resident: 1, at: NOW, proposition: 7 }) };
    expect(projectVillageOutcomes({ ...context, claims }, INPUT).ok).toBe(false);
    expect(projectVillageOutcomes(mismatch, INPUT).ok).toBe(false);
    expect(projectVillageOutcomes(context, { ...INPUT, at: LATER }).ok).toBe(false);
    expect(projectVillageOutcomes({ ...context, prior: old }, INPUT).ok).toBe(false);
    const later = scene(poll(), { at: LATER }).context;
    expect(
      projectVillageOutcomes({ ...later, prior: { ...old, resident: 1 } }, { ...INPUT, at: LATER })
        .ok,
    ).toBe(false);
  });

  it("given unknown fields and unsupported or duplicate recipes when reading a diary then reject the invalid request", () => {
    const { context } = scene();
    expect(projectVillageOutcomes(context, { ...INPUT, formatVersion: 2 }).ok).toBe(false);
    expect(projectVillageOutcomes(context, { ...INPUT, realOutcome: 1 }).ok).toBe(false);
    expect(projectVillageOutcomes(context, { ...INPUT, limit: 65 }).ok).toBe(false);
    expect(projectVillageOutcomes(context, { ...INPUT, plans: [TRAINING, TRAINING] }).ok).toBe(
      false,
    );
    expect(projectVillageOutcomes(context, { ...INPUT, plans: [{ ...TRAINING, id: 99 }] }).ok).toBe(
      false,
    );
    expect(
      projectVillageOutcomes(context, {
        ...INPUT,
        plans: [{ ...JOB, steps: [{ ...CLASS, seconds: 121 }] }],
      }).ok,
    ).toBe(false);
  });
});
