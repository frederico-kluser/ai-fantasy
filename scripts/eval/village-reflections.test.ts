import { expect, it } from "vitest";
import { observeVillageReflections } from "./village-reflections.ts";

it("given one private rumor when comparing ten returns across cuts then only time and the private clock change", () => {
  const observed = observeVillageReflections();
  expect(observed).toMatchObject({
    returns: 10,
    sources: 1,
    spent: 600,
    divergence: null,
    chosen: 28800,
    archiveUnchanged: true,
    privateVoteUnchanged: true,
  });
  expect(observed.spontaneous).toBeGreaterThan(observed.chosen);
  expect(observed.final).toBe(observed.restored);
  expect(observed.initial).not.toBe(observed.final);
});
