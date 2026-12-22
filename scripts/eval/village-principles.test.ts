import { expect, it } from "vitest";
import { observeVillagePrinciples } from "./village-principles.ts";

it("given the loyalty controls when replaying the personal history then risk, regret and the first different cut reproduce", () => {
  const result = observeVillagePrinciples();
  expect(result).toMatchObject({
    differences: [-55, 35, -15],
    urgentWeight: 0,
    hiddenDivergence: null,
    divergence: [86400, 86400],
    guilt: 8000,
    resistance: 88,
    answer: "REJECTED",
    unchanged: true,
    replayDivergence: null,
  });
  expect(result.restored).toBe(result.final);
});
