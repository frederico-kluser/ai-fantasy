import { expect, it } from "vitest";
import { observeVillageLeisure } from "./village-leisure.ts";

it("given equal leisure hours when varying budget and company then only feasible plans spend time and resources", () => {
  const result = observeVillageLeisure();
  expect(result.controls).toMatchObject({
    noIncome: { choice: 23, seconds: 3600, paid: 0 },
    distant: { choice: 23, seconds: 3600, paid: 0 },
    together: { choice: 24, seconds: 3600, paid: 0 },
    ticket: { choice: 20, seconds: 3600, paid: 3 },
    protected: { choice: null, seconds: 0, paid: 0 },
  });
  expect(result.pleasure).toEqual([5000, 2500, 1250, 625]);
  expect(result.sessions.map((row) => row.change.interestAfter)).toEqual([1250, 1562, 1484, 0]);
  expect(result.skill).toBe(1);
  expect(result.divergence).toBeNull();
});
