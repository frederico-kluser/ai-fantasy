import { describe, expect, it } from "vitest";
import { observeMarket } from "./village-market.ts";

describe("R10 local grain controls", () => {
  it("given four pre-ranked books when all 2166 permutations clear then indexed and sorted sales match the original pairs", () => {
    const result = observeMarket();
    expect(result.cases).toMatchObject([
      {
        count: 720,
        price: 9,
        pairs: [
          [3, 0],
          [4, 1],
        ],
      },
      { count: 720, price: 8, pairs: [[3, 0]] },
      { count: 720, price: null, pairs: [] },
      { count: 6, price: null, pairs: [] },
    ]);
    expect(result.divergence).toBeNull();
    expect(result.empty).toBeNull();
    expect(result.posted).toBe(10);
    expect(result.roundedUp).toBe(10);
  });
});
