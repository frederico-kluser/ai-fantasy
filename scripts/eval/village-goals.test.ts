import { expect, it } from "vitest";
import { observeVillageGoals } from "./village-goals.ts";
it("given a private agenda when the day is replayed then the same options and costs persist through urgency", () => {
  const result = observeVillageGoals();
  expect(result).toMatchObject({
    divergence: null,
    urgentRefusal: "URGENT",
    wait: true,
    reservedSeconds: 3600,
  });
  expect(result.final).toBe(result.reopened);
  expect(result.initial).not.toBe(result.final);
});
