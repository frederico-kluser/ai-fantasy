import { describe, expect, it } from "vitest";

import { observeVillageNeeds } from "./village-needs.ts";

describe("the external household profile", () => {
  it("given the last ration when thirst interrupts a rest then both histories agree exactly", () => {
    const result = observeVillageNeeds();
    expect(result).toMatchObject({
      food: 0,
      water: 2,
      hunger: 1804,
      stop: 28_860,
      urgent: ["thirst"],
      consumptionCount: 1,
      divergence: null,
    });
    expect(result.continuous).toBe(result.split);
    expect(result.continuous).not.toBe(result.initial);
  });
});
