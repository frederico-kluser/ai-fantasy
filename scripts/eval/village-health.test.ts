import { describe, expect, it } from "vitest";

import { observeVillageHealth } from "./village-health.ts";

describe("the closed care allocation control", () => {
  it("given two helpers when one can reach only A then the global ceiling beats a local booking", () => {
    const result = observeVillageHealth();
    expect(result).toMatchObject({
      required: 160,
      local: 80,
      alternative: 160,
      ceiling: 160,
      divergence: null,
      partial: { required: 80, reserved: 50, received: 50, missing: 30 },
    });
    expect(result.hashes.local).toBe(result.hashes.reversed);
    expect(result.hashes.local).not.toBe(result.hashes.alternative);
  });
});
