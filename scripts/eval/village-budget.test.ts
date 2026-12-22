import { it, expect } from "vitest";
import { observeVillageBudget } from "./village-budget.ts";

it("given the domestic controls when reopening the same budget then inventory, savings and recipients are identical", () => {
  const run = observeVillageBudget();
  expect(run.marginal).toEqual([6, 2]);
  expect(run.basket).toEqual([11, 12]);
  expect(run.shared).toEqual([1]);
  expect(run.restricted).toEqual([0]);
  expect(run.dependent).toEqual([2]);
  expect(run.partial).toMatchObject({ credit: 7, principal: 3, closing: 4, savings: 0 });
  expect(run.divergence).toBeNull();
});
