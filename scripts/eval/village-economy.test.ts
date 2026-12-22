import { describe, expect, it } from "vitest";

import { observeVillageEconomy } from "./village-economy.ts";

describe("economic audit (ECO-01)", () => {
  it("given the synthetic household when replaying then stocks and assigned rights close", () => {
    const report = observeVillageEconomy();
    expect(report).toMatchObject({
      opening: [10, 2],
      split: [7, 3],
      closing: [7, 2, 1],
      losses: [1, 1],
      tool: { id: 50, condition: 8000, shares: [6000, 4000] },
      titles: [0, 4],
      incompatible: "INCOMPATIBLE_LOTS",
      duplicate: "INVALID_AUTHORIZATION",
      divergence: null,
    });
    expect(report.hashes.initial).toMatch(/^[0-9a-f]{16}$/);
    expect(report.hashes.final).not.toBe(report.hashes.initial);
  });
});
