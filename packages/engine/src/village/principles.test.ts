import { describe, it, expect } from "vitest";
import { instant, value } from "../../test/support/village.ts";
import {
  ACCEPTANCE,
  ATTEMPT,
  BREACH,
  DRAW,
  NOW,
  PLAN,
  REJECTION,
  WARNING,
  WORD,
  moralScene,
  reopened,
  withConviction,
} from "../../test/support/village-principles.ts";
import { hashState } from "../session/hash.ts";
import { advanceVillageEmotions, createVillageEmotions, readVillageEmotions } from "./emotions.ts";
import { indexVillageEpisodes } from "./episodes.ts";
import {
  assessVillagePrinciple,
  proposeVillageConduct,
  villageConscienceAt,
} from "./principles.ts";

type Scene = ReturnType<typeof moralScene>["context"];
function assess(context: Scene, request: unknown = PLAN) {
  return value(assessVillagePrinciple(context, request));
}
function proposed(warnings: Parameters<typeof moralScene>[0] = [WARNING]) {
  const { context } = moralScene(warnings);
  return value(proposeVillageConduct(context, PLAN, DRAW));
}
function recorded(notices: NonNullable<Parameters<typeof moralScene>[0]>, at = NOW + 30) {
  const { context } = moralScene([WARNING, ...notices]);
  return value(villageConscienceAt({ ...context, proposals: [proposed()] }, WORD, instant(at)));
}

describe("personal principles and responsibility (MEN-05)", () => {
  it("given a promise when a dependent faces harm then the same opportunities yield the three R07 contrasts before drawing", () => {
    const ordinary = assess(moralScene().context);
    const danger = moralScene([WARNING]).context;
    const threatened = assess(danger);
    const deep = assess(danger, withConviction(130));
    expect(ordinary.conflict).toMatchObject({
      advantage: 25,
      resistance: 80,
      difference: -55,
      verdict: "RESIST",
    });
    expect(threatened.conflict).toMatchObject({
      advantage: 115,
      resistance: 80,
      difference: 35,
      verdict: "PREFER_VIOLATION",
    });
    expect(deep.conflict).toMatchObject({
      advantage: 115,
      resistance: 130,
      difference: -15,
      verdict: "RESIST",
    });
    expect(threatened.panel.options).toMatchObject([
      { id: 10, expected: 10, utility: 10 },
      { id: 20, expected: 125, utility: 45 },
      { source: "WAIT", utility: -90 },
    ]);
    expect(ordinary.panel.best.id).toBe(10);
    expect(threatened.panel.best.id).toBe(20);
    expect(deep.panel.best.id).toBe(10);
  });

  it("given a trivial reward when conviction rises then betrayal can lose without becoming physically impossible", () => {
    const { context } = moralScene([], { reward: 1 });
    const free = assess(context, withConviction(0));
    const equal = assess(context, withConviction(1));
    const deep = assess(context, withConviction(130));
    expect(free.conflict.difference).toBe(1);
    expect(equal.conflict.verdict).toBe("TIED");
    expect(deep.conflict.difference).toBe(-129);
    expect(deep.panel.options[1]).toMatchObject({ weight: 1, reason: null });
    expect(deep.panel.options[0]?.weight).toBeGreaterThan(1);
  });

  it("given an emergency when the promise has no physical alternative then conviction cannot restore a prohibited task", () => {
    const result = assess(moralScene([WARNING], { urgent: true }).context);
    expect(result.conflict).toMatchObject({ difference: null, verdict: "BLOCKED" });
    expect(result.panel.options[1]).toMatchObject({ reason: "URGENT", weight: 0, utility: null });
    expect(result.panel.best.source).toBe("NEED");
  });

  it("given a warning outside the actor's view when assessing then no private response or later news affects the cut", () => {
    const before = assess(moralScene().context);
    expect(assess(moralScene([{ ...WARNING, recipient: 1 }]).context)).toStrictEqual(before);
    expect(assess(moralScene([{ ...WARNING, actor: 1 }]).context)).toStrictEqual(before);
    expect(assess(moralScene([{ ...WARNING, observed: true }]).context)).toStrictEqual(before);
    expect(assess(moralScene([{ ...WARNING, delivered: NOW + 1 }]).context)).toStrictEqual(before);
  });

  it("given equivalent ways to betray a friend when only the labels differ then the cost follows the entire group with one addressed proposal", () => {
    const { context } = moralScene([WARNING], { duplicate: true });
    const before = hashState(context);
    const choice = value(proposeVillageConduct(context, PLAN, DRAW));
    expect(choice.receipt).toEqual(proposed().receipt);
    expect(choice.receipt.address).toMatchObject({
      entity: 0,
      purpose: 84,
      cause: 17,
      position: 0,
    });
    expect(choice.panel.options[2]).toMatchObject({ utility: 45, weight: 0 });
    expect(choice.selected).toEqual({ source: "TASK", id: 20 });
    expect(choice.violates).toBe(true);
    expect(choice.conscience.breaches).toEqual([]);
    expect(
      value(villageConscienceAt({ ...context, proposals: [choice] }, WORD, instant(NOW))),
    ).toStrictEqual(choice.conscience);
    expect(hashState(context)).toBe(before);
  });

  it("given perceived responsibility for an executed betrayal when appraising then the actor receives exactly one grounded guilt signal", () => {
    const { context, body } = moralScene([WARNING, BREACH, BREACH]);
    const actual = { ...context, proposals: [proposed()] };
    const state = value(villageConscienceAt(actual, WORD, instant(NOW)));
    const episodes = value(indexVillageEpisodes(context.archive, context.impressions));
    const initial = value(createVillageEmotions(body, { formatVersion: 1, baselines: {} }));
    const batch = { episodes, document: state.appraisal };
    const emotion = value(advanceVillageEmotions(initial, body, batch));
    expect(state.breaches).toMatchObject([
      { cause: 17, task: 20, guilt: 8000, before: 80, after: 88, repair: null },
    ]);
    expect(state.conviction).toBe(88);
    expect(readVillageEmotions(emotion).emotions.guilt).toBe(8000);
    expect(advanceVillageEmotions(emotion, body, batch).ok).toBe(false);
  });

  it("given an act before the actor perceives it when replaying later then guilt starts only at receipt and lasting resistance follows the actor", () => {
    const acted = { ...BREACH, delivered: NOW + 10 };
    const { context } = moralScene([WARNING, acted], { at: NOW + 60 });
    const actual = { ...context, proposals: [proposed()] };
    const late = value(villageConscienceAt(actual, WORD, instant(NOW + 10)));
    const next = { ...PLAN, risk: { ...PLAN.risk, at: NOW + 60 } };
    expect(value(villageConscienceAt(actual, WORD, instant(NOW))).breaches).toEqual([]);
    expect(late.breaches).toMatchObject([{ at: NOW + 10, actedAt: NOW, guilt: 8000 }]);
    expect(value(assessVillagePrinciple(actual, next)).conflict).toMatchObject({
      resistance: 88,
      difference: -63,
    });
    expect(recorded([{ ...BREACH, importance: 0 }]).conviction).toBe(80);
    expect(recorded([{ ...BREACH, recipient: 1 }]).breaches).toEqual([]);
    expect(recorded([{ ...BREACH, actor: 1 }]).breaches).toEqual([]);
  });

  it("given rejected or accepted repair when the response reaches the actor then the original breach and durable consequences remain", () => {
    const awaiting = recorded([BREACH, ATTEMPT, REJECTION], NOW + 20);
    const refused = recorded([BREACH, ATTEMPT, REJECTION, REJECTION]);
    const accepted = recorded([BREACH, ATTEMPT, ACCEPTANCE]);
    expect(awaiting.breaches[0]?.repair).toMatchObject({ attempt: 9, answer: null });
    expect(refused.breaches).toMatchObject([
      { cause: 17, guilt: 8000, repair: { attempt: 9, answer: "REJECTED", answeredAt: NOW + 30 } },
    ]);
    expect(accepted.breaches[0]?.repair?.answer).toBe("ACCEPTED");
    expect(accepted.conviction).toBe(refused.conviction);
    expect(accepted.conviction).toBe(88);
    expect(accepted.appraisal).toBeNull();
  });

  it("given faded details when reopening the same causes then neither a second appraisal nor automatic forgiveness appears", () => {
    const { context } = moralScene([WARNING, BREACH, ATTEMPT, REJECTION]);
    const actual = { ...context, proposals: [proposed()] };
    const old = instant(NOW + 900000000);
    const episodes = value(indexVillageEpisodes(context.archive, context.impressions));
    const faded = value(episodes.read({ observer: { kind: "RESIDENT", resident: 0 }, at: old }));
    expect(faded.entries[1]).toMatchObject({ details: [] });
    const original = value(villageConscienceAt(actual, WORD, old));
    const opened = {
      ...actual,
      archive: reopened(context.archive),
      impressions: reopened(context.impressions),
    };
    expect(value(villageConscienceAt(opened, reopened(WORD), old))).toStrictEqual(original);
    expect(original.breaches).toMatchObject([
      { cause: 17, guilt: 8000, repair: { answer: "REJECTED" } },
    ]);
    expect(original.appraisal).toBeNull();
  });

  it("given unsupported action or conflicting responses when reconstructing then no false guilt or partial repair escapes", () => {
    const confirmed = [proposed()];
    const refused = [proposed([])];
    const wrong = { ...BREACH, code: 10 };
    const orphan = moralScene([REJECTION]).context;
    const mismatch = moralScene([WARNING, wrong]).context;
    const conflict = moralScene([WARNING, BREACH, ATTEMPT, REJECTION, ACCEPTANCE]).context;
    const unknown = moralScene([WARNING, BREACH, ATTEMPT, { ...REJECTION, code: 10 }]).context;
    const recorded = moralScene([BREACH]).context;
    const at = instant(NOW + 60);
    expect(villageConscienceAt({ ...orphan, proposals: confirmed }, WORD, at).ok).toBe(false);
    expect(villageConscienceAt({ ...mismatch, proposals: confirmed }, WORD, at).ok).toBe(false);
    expect(villageConscienceAt({ ...conflict, proposals: confirmed }, WORD, at).ok).toBe(false);
    expect(villageConscienceAt({ ...unknown, proposals: confirmed }, WORD, at).ok).toBe(false);
    expect(villageConscienceAt({ ...recorded, proposals: refused }, WORD, at).ok).toBe(false);
    expect(villageConscienceAt(recorded, WORD, at).ok).toBe(false);
  });

  it("given a proposal from an incompatible personal history when a receipt is linked then no counterfactual guilt can enter the journal", () => {
    const choice = proposed();
    const { context } = moralScene([BREACH]);
    const actual = { ...context, proposals: [choice] };
    expect(villageConscienceAt(actual, WORD, instant(NOW)).ok).toBe(false);
  });

  it("given an existing choice when the same occasion is repriced then a conflicting proposal is refused", () => {
    const choice = proposed();
    const { context } = moralScene([WARNING]);
    const prior = { ...context, proposals: [choice] };
    expect(proposeVillageConduct(prior, withConviction(130), DRAW).ok).toBe(false);
    expect(value(proposeVillageConduct(prior, PLAN, DRAW))).toStrictEqual(choice);
  });

  it("given out of order recording when a future response was appended first then guilt still uses the actor's original episode alias", () => {
    const actual = recorded([REJECTION, ATTEMPT, BREACH]);
    expect(actual.breaches[0]).toMatchObject({
      alias: 3,
      guilt: 8000,
      repair: { answer: "REJECTED" },
    });
  });

  it("given the same original proposal twice when reopening an act then the identical copy neither blocks nor multiplies remorse", () => {
    const choice = proposed();
    const { context } = moralScene([WARNING, BREACH]);
    const duplicate = { ...context, proposals: [choice, choice] };
    const result = value(villageConscienceAt(duplicate, WORD, instant(NOW)));
    expect(result.conviction).toBe(88);
    expect(result.breaches).toHaveLength(1);
  });

  it("given a later decision shaped by remorse when its first receipt is missing then the second choice cannot silently lose that history", () => {
    const first = proposed();
    const alert = { ...WARNING, at: NOW + 60 };
    const next = { ...PLAN, risk: { ...PLAN.risk, at: NOW + 60 } };
    const input = moralScene([WARNING, BREACH, alert], { at: NOW + 60 }).context;
    const second = value(
      proposeVillageConduct({ ...input, proposals: [first] }, next, { ...DRAW, cause: 18 }),
    );
    const action = { ...BREACH, at: NOW + 61, cause: 18 };
    const full = moralScene([WARNING, BREACH, alert, action]).context;
    const gap = moralScene([WARNING, alert, action]).context;
    const proposals = [first, second];
    const at = instant(NOW + 62);
    expect(second.conflict.resistance).toBe(88);
    expect(value(villageConscienceAt({ ...full, proposals }, WORD, at)).conviction).toBe(96);
    expect(villageConscienceAt({ ...gap, proposals }, WORD, at).ok).toBe(false);
  });

  it("given a foreign perspective or forged occasion when proposing then the input is rejected", () => {
    const { context } = moralScene();
    expect(
      assessVillagePrinciple(context, { ...PLAN, principle: { ...WORD, resident: 2 } }).ok,
    ).toBe(false);
    expect(assessVillagePrinciple(context, { ...PLAN, keep: 20 }).ok).toBe(false);
    expect(assessVillagePrinciple(context, { ...PLAN, violate: 99 }).ok).toBe(false);
    expect(assessVillagePrinciple(context, { ...PLAN, hiddenTrust: 1 }).ok).toBe(false);
    expect(proposeVillageConduct(context, PLAN, { ...DRAW, cause: -1 })).toEqual({
      ok: false,
      error: { code: "INVALID_DRAW" },
    });
  });
});
