import { expect, it } from "vitest";
import { observeVillagePopulation, checkPopulationPartitions } from "./village-population.ts";

it("given the three manifests when replaying then no orphan, truncation or observation drift survives", () => {
  const proof = observeVillagePopulation();
  expect(proof.openings).toMatchObject([
    { people: 100, homes: 25, parents: 50, workers: 50, cash: 3800, meeting: 100, checked: true },
    { people: 200, homes: 50, parents: 100, workers: 100, cash: 7600, meeting: 200, checked: true },
    {
      people: 300,
      homes: 75,
      parents: 150,
      workers: 150,
      cash: 11400,
      meeting: 300,
      checked: true,
    },
  ]);
  expect(proof.descendant).toMatchObject({
    resident: 300,
    ordinal: 2,
    housing: "SETTLED",
    count: 301,
    block: proof.openings[2]?.block,
  });
  expect(proof.independentBlocks).toBe(4);
  expect(proof.census.residents).toEqual({
    count: 305,
    peak: 305,
    personSeconds: 26136305,
    personDays: 302,
    remainderSeconds: 43505,
  });
  expect(proof.census.block).toBe(proof.openings[2]?.block);
});

it("given a branch in the pilot when reserving its descendants then the partition is refused", () => {
  const pilot = { block: "aaabbbcccdddeeff", part: "PILOT" };
  expect(checkPopulationPartitions([pilot, { ...pilot, part: "RESERVE" }])).toBe(false);
  expect(
    checkPopulationPartitions([pilot, pilot, { block: "fffeeecccdddeeff", part: "RESERVE" }]),
  ).toBe(true);
});
