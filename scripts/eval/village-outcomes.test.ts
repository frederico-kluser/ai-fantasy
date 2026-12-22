import { expect, it } from "vitest";
import { observeVillageOutcomes } from "./village-outcomes.ts";

it("given the apprentice's choices when reopening both private histories then enumeration and first divergent cuts match", () => {
  const result = observeVillageOutcomes();
  expect(result).toMatchObject({
    exact: 4,
    projected: 4,
    limited: 3,
    regret: 1,
    initialSame: true,
    divergence: [86400, 86460],
    replayDivergence: null,
    errors: 1,
    diagnosticSame: true,
    unchanged: true,
  });
  expect(result.final).toBe(result.reopened);
});
