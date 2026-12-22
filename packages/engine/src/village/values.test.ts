import { it, expect } from "vitest";
import { instant, value } from "../../test/support/village.ts";
import { baseHousing, titleTransfer } from "../../test/support/village-housing.ts";
import { baseFoundation, residentId } from "../../test/support/village-foundation.ts";
import {
  bereavement,
  alone,
  care,
  eightGifts,
  experience,
  father,
  food,
  history,
  home,
  ideal,
  options,
  ring,
  share,
} from "../../test/support/village-values.ts";
import { exercises, upbringing } from "../../test/support/village-traits.ts";
import { formVillageTraits } from "./formation.ts";
import { rightsOfResident, transferHousingTitle } from "./housing.ts";
import { villageValuesAt, valueOfTarget, scoreVillageBenefits } from "./values.ts";

function personal(rows: Parameters<typeof history>[0], target = ring) {
  const { context, document } = history(rows);
  return valueOfTarget(value(villageValuesAt(context, document, instant(2000))), target);
}

it("given a cheap family ring when its quote changes then affection and practical usefulness persist", () => {
  const old = [...eightGifts(), experience("UTILITY", 700), experience("EXCHANGE", 2)];
  const start = personal(old);
  const end = personal([...old, experience("EXCHANGE", 1)]);
  expect(start).toMatchObject({ exchange: 2, utility: 700 });
  expect(start?.attachment).toBeGreaterThan(8500);
  expect(end).toMatchObject({ exchange: 1, utility: 700, attachment: start?.attachment });
  expect(end?.history.at(-1)).toMatchObject({
    axis: "EXCHANGE",
    before: 2,
    after: 1,
    cause: 1011,
    at: 111,
  });
});

it("given a stable price when a family experience changes then only attachment moves", () => {
  const start = personal([experience("EXCHANGE", 2)]);
  const end = personal([experience("EXCHANGE", 2), experience("ATTACHMENT", 8000)]);
  expect(start).toMatchObject({ exchange: 2, attachment: 0 });
  expect(end).toMatchObject({ exchange: 2, attachment: 2000 });
});

it("given a former home when legal title changes then the seller keeps a personal association", () => {
  const foundation = baseFoundation();
  const sold = value(transferHousingTitle(foundation, baseHousing(foundation), titleTransfer({})));
  const rights = rightsOfResident(sold.housing, residentId(0), instant(2000));
  expect(rights).not.toContainEqual(expect.objectContaining({ kind: "TITLE", place: 0 }));
  expect(personal(eightGifts(home), home)?.attachment).toBeGreaterThan(8500);
});

it("given a loved but unreliable father when the child feels anger then attachment and duty survive", () => {
  const rows = [
    ...eightGifts(father),
    experience("TRUST", 500, father),
    experience("DUTY", 8000, father),
    experience("ANGER", 9000, father),
  ];
  const result = personal(rows, father);
  expect(result).toMatchObject({ trust: 500, duty: 2000, anger: 9000 });
  expect(result?.attachment).toBeGreaterThan(8500);
});

it("given an ideal when valued for identity then a missing quote remains unknown", () => {
  const result = personal([experience("IDENTITY", 8000, ideal)], ideal);
  expect(result).toMatchObject({ identity: 2000, exchange: null });
});

it("given a private receipt of a neighbour when citing the same local number then it supplies no evidence", () => {
  const { context, document } = history(eightGifts(), 1);
  expect(villageValuesAt(context, document, instant(2000))).toEqual({
    ok: false,
    error: { code: "INVALID_EVIDENCE" },
  });
});

it("given a record with altered subject when projecting it then the other home cannot acquire this memory", () => {
  const { context, document } = history([experience("ATTACHMENT", 8000, home)]);
  const wrong = {
    ...document,
    experiences: [{ ...document.experiences[0], target: { kind: "HOME", id: 1 } }],
  };
  expect(villageValuesAt(context, wrong, instant(2000))).toEqual({
    ok: false,
    error: { code: "INVALID_EVIDENCE" },
  });
});

it("given a duplicate experience when applying it twice then its cause cannot teach twice", () => {
  const { context, document } = history(eightGifts());
  const duplicate = { ...document, experiences: document.experiences.concat(document.experiences) };
  expect(villageValuesAt(context, duplicate, instant(2000))).toEqual({
    ok: false,
    error: { code: "DUPLICATE_EXPERIENCE" },
  });
});

it("given future receipts when replaying a reversed input then the visible prefix is unchanged", () => {
  const { context, document } = history(eightGifts());
  const reversed = { ...document, experiences: document.experiences.toReversed() };
  const before = value(villageValuesAt(context, document, instant(100)));
  const later = value(villageValuesAt(context, document, instant(102)));
  expect(valueOfTarget(before, ring)).toBeNull();
  expect(valueOfTarget(later, ring)?.history).toHaveLength(2);
  expect(villageValuesAt(context, reversed, instant(102))).toEqual({ ok: true, value: later });
});

function points(input: unknown) {
  return value(scoreVillageBenefits(input));
}

it("given maximum deprivation when sharing without a floor then social relief contributes zero", () => {
  const result = points(share);
  expect(points(alone).total).toBe(8000);
  expect(result.total).toBe(7000);
  expect(result.lines).toContainEqual(
    expect.objectContaining({ dimension: "CARE", raw: 6000, retained: 0, points: 0 }),
  );
  expect(result.total - points(alone).total).toBe(-1000);
});

it("given a twenty percent social floor when food is scarce then sharing gains two hundred points", () => {
  const result = points({ ...share, floor: 2000 });
  expect(result.lines).toContainEqual(
    expect.objectContaining({ dimension: "CARE", raw: 6000, retained: 2000, points: 1200 }),
  );
  expect(result.total - points({ ...alone, floor: 2000 }).total).toBe(200);
});

it("given a promise to share when only the promise is removed then the disadvantage returns", () => {
  const promise = { cause: 91, broken: true, cost: 1500 };
  const broken = points({ ...alone, promise });
  const kept = points({ ...share, promise: { ...promise, broken: false } });
  expect(broken.promiseCost).toBe(1500);
  expect(kept.total - broken.total).toBe(500);
  expect(kept.total - points(alone).total).toBe(-1000);
});

it("given the same caregiver benefit twice when scoring then only one copy counts", () => {
  const result = points({ ...options, lowerDeficit: 0, benefits: [care, care] });
  expect(result.total).toBe(6000);
  expect(result.duplicates).toBe(1);
  expect(result.lines).toHaveLength(1);
});

it("given two values for one cause when scoring then neither copy dominates by input order", () => {
  const conflict = { ...share, benefits: [care, { ...care, after: 1000 }] };
  expect(scoreVillageBenefits(conflict)).toEqual({
    ok: false,
    error: { code: "BENEFIT_CONFLICT" },
  });
});

it("given care for two people when evaluating the same interval then each recipient retains the benefit", () => {
  const other = { ...care, beneficiary: 2 };
  const result = points({ ...options, lowerDeficit: 0, benefits: [care, other] });
  expect(result.total).toBe(12000);
  expect(result).toEqual(points({ ...options, lowerDeficit: 0, benefits: [other, care] }));
});

it("given separate causes of relief when both fill the same deficit then the result saturates once", () => {
  expect(points({ ...alone, benefits: [food, { ...food, cause: 15 }] }).total).toBe(10000);
});

it("given equal relief when the initial deficit differs then a quadratic model distinguishes urgency", () => {
  expect(
    points({ ...alone, curve: "SQUARED", benefits: [{ ...food, before: 9000, after: 7000 }] })
      .total,
  ).toBe(3200);
  expect(
    points({ ...alone, curve: "SQUARED", benefits: [{ ...food, before: 3000, after: 1000 }] })
      .total,
  ).toBe(800);
});

it("given a blocked option when scoring then there is no selectable zero price substitute", () => {
  expect(scoreVillageBenefits({ ...share, available: false })).toEqual({
    ok: false,
    error: { code: "UNAVAILABLE" },
  });
});

it("given a parent who died when hearing the news then the remembered attachment does not vanish", () => {
  const { context, document } = history(eightGifts(father));
  const atLoss = { ...context, archive: bereavement(context.archive) };
  const before = value(villageValuesAt(atLoss, document, instant(1499)));
  const after = value(villageValuesAt(atLoss, document, instant(1500)));
  expect(after.targets).toEqual(before.targets);
  expect(valueOfTarget(after, father)?.attachment).toBeGreaterThan(8500);
});

it("given an adult trait when reviewing two earlier duties then it affects only the later stimulus", () => {
  const childhood = upbringing(exercises(), 200000);
  const formation = value(formVillageTraits(childhood.context, childhood.document));
  const duty = experience("DUTY", 8000, father);
  const first = history([duty]);
  const second = history([duty], 0, 190000);
  const old = value(
    villageValuesAt({ ...first.context, formation }, first.document, instant(200000)),
  );
  const later = value(
    villageValuesAt({ ...second.context, formation }, second.document, instant(200000)),
  );
  expect(valueOfTarget(old, father)).toMatchObject({ duty: 2000, history: [{ priorTrait: 0 }] });
  expect(valueOfTarget(later, father)).toMatchObject({
    duty: 2012,
    history: [{ priorTrait: 500 }],
  });
});

it("given another resident's profile when opening a journal then the profile cannot serve as evidence", () => {
  const { context, document } = history(eightGifts());
  expect(villageValuesAt(context, { ...document, resident: 1 }, instant(1000))).toEqual({
    ok: false,
    error: { code: "INVALID_VALUES" },
  });
});

it("given a false promise of relief when its period is empty then the unverifiable proposal is refused", () => {
  expect(scoreVillageBenefits({ ...share, until: share.from })).toEqual({
    ok: false,
    error: { code: "INVALID_BENEFIT" },
  });
});

it("given an effective gain and time lost when both matter then the residual cost is subtracted once", () => {
  const result = points({ ...alone, cost: 700, benefits: [food, food] });
  expect(result).toMatchObject({ cost: 700, total: 7300, duplicates: 1 });
});

it("given half suppressed social relief when the lower deficit is 7500 then a floor of twenty percent keeps sixty percent", () => {
  const result = points({ ...share, lowerDeficit: 7500, floor: 2000 });
  expect(result.total).toBe(10600);
});
