import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { changedLines, lineOf } from "./village-quotas.ts";
import { digestOf, projectVillage } from "./village-quotas-projection.ts";
import { drawRecipe, RECIPE_WORDS, type Recipe } from "./village-quotas-recipe.ts";

const file = (name: string) =>
  readFileSync(new URL(`../../eval/native/${name}.txt`, import.meta.url), "utf8");
const preset = (days: number): Recipe => [
  ...[100, 0, 770100, 7703, days],
  ...Array<number>(19).fill(0),
];
/** One loan is due on day 120. The debtor of this fair village has three coins left. */
const debtor = (days: number): Recipe => [
  ...[101, 2, 3572187993, 2055342292, days, 34, 34, 1, 8, 27, 53, 14, 16, 67, 12, 6, 16],
  ...[5, 4, 1, 1, 1, 1_000_000, 600],
];
/** In this crisis homes 7 and 9 were founded with less than the four coins of a loan. */
const lenders: Recipe = [
  ...[100, 3, 2509533755, 2965939981, 122, 10, 2, 1, 10, 18, 50, 11, 12, 98, 1, 98, 15],
  ...[4, 3, 3, 45, 1, 300, 600],
];

describe("village references for the native engine", () => {
  it("given the historical preset when projecting day 181 then its stored digest is reproduced", () => {
    const stored = file("village").split("\n", 1).join("").split(" ")[4];
    expect(digestOf(projectVillage(preset(181)).state)).toBe(stored);
  });

  it("given lenders without four coins when the year opens then only the funded loans exist", () => {
    expect(projectVillage(lenders).terms.slice(-2)).toEqual([2, 2]);
  });

  it("given a debtor without cash on the due date when the year ends then the debt remains open", () => {
    expect(projectVillage(debtor(365)).terms.slice(-2)).toEqual([1, 0]);
  });

  it("given quotas outside the accepted ranges when projecting then the refusal is kept", () => {
    expect(lineOf(preset(0).with(5, 1))).toMatch(/ = refused INVALID_REQUEST$/);
  });

  it("given the same seed when drawing twice then the recipe repeats and stays inside 32 bits", () => {
    const rows = Array.from({ length: 40 }, (_, index) => drawRecipe(7, index));
    expect(rows).toEqual(rows.map((_, index) => drawRecipe(7, index)));
    expect(rows.every((row) => row.length === RECIPE_WORDS)).toBe(true);
    expect(rows.flat().every((word) => word === word >>> 0)).toBe(true);
  });

  it("given a stored line with another result when verifying then the current line is reported", () => {
    const line = lineOf(preset(0));
    expect(changedLines(`${line}\n${line.replace(/ = .*/, " = refused INVALID_YEAR")}\n`)).toEqual([
      line,
    ]);
  });

  it("given the first and the refused references when recomputing then no line changes", () => {
    const lines = file("village-quotas").trimEnd().split("\n");
    const sample = [...lines.slice(0, 6), ...lines.slice(-12)];
    expect(changedLines(sample.join("\n"))).toEqual([]);
  });
});
