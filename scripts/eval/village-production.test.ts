import { describe, expect, it } from "vitest";

import { observeVillageProduction } from "./village-production.ts";

describe("production evidence", () => {
  it("given the recorded workshop when replaying then all variants conserve mass and detect a false credit", () => {
    expect(observeVillageProduction()).toMatchObject({
      divergence: null,
      balanced: true,
      falseCreditDetected: true,
      counterfeitStockReconciles: true,
      prefixPreserved: true,
      spill: { grain: 7, waste: 3 },
      chain: { grain: 0, flour: 0, bran: 1, food: 7, waste: 2 },
      poorHarvest: { grain: 6, waste: 4 },
      interrupted: { batches: 0, free: 10, progress: 30 },
      resumed: { batches: 1, flour: 8 },
      contest: { completed: 1, refused: 1, draws: 1 },
    });
  });
});
