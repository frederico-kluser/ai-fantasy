import { expect, it } from "vitest";
import { runMortalityCase, checkMortalityClock } from "./village-mortality.ts";

it("given one death before payday when the opening is restored then the same estate and private receipts survive", () => {
  const result = runMortalityCase();
  expect(result.initial).toMatch(/^[0-9a-f]{16}$/);
  expect(result.replay).toBe(result.digest);
  expect(result.inverted).toBe(result.digest);
  expect(result).toMatchObject({
    time: 36000,
    expires: [5400, 1800, 0],
    payments: [22],
    balances: [27, 10],
    outstanding: [7],
    dependents: [2],
    copies: [0, 1],
    facts: 1,
  });
});

it("given the registered seeds when compared to an independent logarithm then the first thresholds agree", () => {
  const result = checkMortalityClock(64);
  expect(result).toMatchObject({ samples: 64, errors: 0, invalid: 0 });
});
