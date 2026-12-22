import { expect, it } from "vitest";
import { observeVillageCustoms } from "./village-customs.ts";

it("given an identical gesture in conflicting groups when varying experience and costs then the same public act admits different motives", () => {
  const result = observeVillageCustoms();
  expect(result.compliance).toEqual(["DO", "REFUSE"]);
  expect(result.motives).toEqual(["COERCION", "EXPERIENCE"]);
  expect(result.models).toEqual(["DO", "WAIT"]);
  expect(result.scope).toEqual(["REFUSE", "WAIT"]);
  expect(result.samePublicAct).toBe(true);
  expect(result.samePrefix).toBe(true);
  expect(result.grid).toEqual({
    cases: 242,
    DO: 115,
    REFUSE: 115,
    WAIT: 12,
    COERCION: 90,
    EXPERIENCE: 140,
  });
  expect(result.divergence).toBeNull();
  expect(result.restored).toBe(result.final);
});
