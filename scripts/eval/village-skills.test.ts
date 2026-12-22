import { expect, it } from "vitest";
import { classroomCase } from "./village-skills-fixtures.ts";
import { observeVillageSkills } from "./village-skills.ts";

it("given two siblings raised in distinct households when changing only the teaching opportunity then skill follows actual contact", () => {
  const result = observeVillageSkills();
  expect(result.parents).toEqual([
    [0, 1],
    [0, 1],
  ]);
  expect(result.adopters).toEqual([[4], []]);
  expect(result.taught.learners).toEqual([2]);
  expect(result.switched.learners).toEqual([8]);
  expect(result.seen.skill).toBe(2600);
  expect(result.taught.skill).toBe(3800);
  expect(result.partial.firstSuccess).toBeNull();
  expect(result.left.available).toBe(0);
  expect(result.mistake.errors).toBe(1);
  expect(result.mistake.skill).toBe(2600);
  expect(result.taught.firstSuccess).toBe(90);
  expect(result.taught.firstUse).toBe(120);
  expect(result.taught.samples).toBe(3);
  expect(result.taught.material).toBe(9);
  expect(result.taught.work).toBe(10);
  expect(result.mistake.work).toBe(0);
  expect(result.matches).toEqual([true, true]);
  expect(result.divergence).toBeNull();
  expect(result.final).toBe(result.restored);
});

it("given a shared mistake when a deliberate lesson corrects it then the first differing event is the instruction itself", () => {
  const result = observeVillageSkills();
  expect(result.correction).toEqual({ event: 10, at: 85570, identicalBefore: true });
  expect(result.taught.teacherSeconds).toBe(40);
  expect(result.mistake.teacherSeconds).toBe(0);
});

it("given the registered method identifiers when renaming the catalog then both pairs retain the declared prerequisite", () => {
  const regular = classroomCase("TAUGHT").journal;
  const changed = classroomCase("TAUGHT", false, 45).journal;
  expect(regular.catalog).toMatchObject([
    { id: 10, prerequisites: [] },
    { id: 20, prerequisites: [10] },
  ]);
  expect(changed.catalog).toMatchObject([
    { id: 46, prerequisites: [45] },
    { id: 45, prerequisites: [] },
  ]);
});
