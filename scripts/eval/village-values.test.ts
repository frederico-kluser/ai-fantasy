import { it, expect } from "vitest";
import { observeValues } from "./village-values.ts";

it("given the registered sharing profiles when private receipts are restored then the three causal differences survive", () => {
  const report = observeValues();
  expect(report.deltas).toEqual([-1000, 200, 500]);
  expect(report.replayed).toBe(report.final);
  expect(report.ring).toMatchObject({ exchange: 2, utility: 700 });
  expect(report.ring.attachment).toBeGreaterThan(8500);
  expect(report.home).toMatchObject({ ownsBefore: true, ownsAfter: false });
  expect(report.home.after).toBe(report.home.before);
});
