import { expect, it } from "vitest";
import { observeMaterialGoals } from "./village-material-goals.ts";
it("given the same rented shelter across two daily closures when replaying then hidden wealth changes no priority", () => {
  const result = observeMaterialGoals();
  expect(result).toMatchObject({
    divergence: null,
    hiddenUnchanged: true,
    shelter: 0,
    first: "OPEN",
    last: "SATISFIED",
  });
  expect(result.final).toEqual(result.restored);
  expect(result.initial).not.toBe(result.final);
});
