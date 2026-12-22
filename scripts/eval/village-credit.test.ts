import { expect, it } from "vitest";
import { observeVillageCredit } from "./village-credit.ts";

it("given the R10 credit example when clearing independent obligations then cash and claims close in either event order", () => {
  const observed = observeVillageCredit();
  expect(observed.limits).toEqual([100, 29, 28, 33, 23, 23, 25, 30, 28, 28]);
  expect(observed.nominal).toEqual([30, 33, 20, 20, 20, 15]);
  expect(observed.afterPayment).toMatchObject({
    creditorCash: 83,
    debtorCash: 37,
    creditorNet: 103,
    debtorNet: 17,
  });
  expect(observed.restored).toBe(observed.final);
  expect(observed.statuses).toEqual(["OVERDUE", "OPEN", "SETTLED"]);
});
