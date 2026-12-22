import { expect, it } from "vitest";
import { observeVillageRisk, checkRiskTable } from "./village-risk.ts";

it("given paired missions when changing only one channel then each difference is local and replayable", () => {
  const result = observeVillageRisk();
  expect(result).toMatchObject({
    control: 2,
    downside: 4,
    cautious: -1,
    courageous: 2,
    asymmetric: -2,
    supported: 8,
    duplicateSame: true,
    confidenceSame: true,
    waiting: -8,
    pressured: -18,
    lateDivergence: null,
    replayDivergence: null,
    unchanged: true,
    divergence: [86400, 86400],
  });
  expect(result.final).toBe(result.restored);
});

it("given the integer table when comparing to logit over the complete grid then no option misses the specified tolerance", () => {
  const result = checkRiskTable();
  expect(result.maximumError).toBeLessThan(0.001);
  expect(result.bound).toBeLessThan(0.001);
  expect(result.temperatures).toEqual([1, 2, 4, 8, 16]);
  expect(result.sixth).toMatchObject({ maximum: 0, topFive: 0 });
  expect(result.sixth.logit).toBeGreaterThan(0);
});
