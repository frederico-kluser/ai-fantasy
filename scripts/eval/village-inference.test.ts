import { expect, it } from "vitest";

import { observeVillageInference } from "./village-inference.ts";

it("given hidden exchanges and two suspicious speakers when replaying then clues alone change the private result", () => {
  expect(observeVillageInference()).toMatchObject({
    beforeSame: true,
    afterSame: false,
    firstDifference: [100, 101],
    restored: true,
    sameFacts: true,
    futureInvisible: true,
    suspicions: ["POSSIBLE_BLUFF", "POSSIBLE_BLUFF"],
    privateChange: true,
    sameWithHiddenIntent: true,
    bluff: "POSSIBLE_BLUFF",
    cycles: [
      { reason: "CYCLE", used: 4 },
      { reason: "CYCLE", used: 4 },
    ],
    truncated: { reason: "BUDGET", used: 4, remaining: 0, discarded: 1 },
    ceiling: { limit: 64, used: 64, discarded: 1 },
  });
});
