import { describe, expect, it } from "vitest";

import { compareSchedules, scenarioComparison } from "./village-schedule.ts";

describe("village schedule strategy comparison (TEM-03)", () => {
  it("given the sparse, simultaneous, dense and cancelled loads when comparing strategies then every processed order matches", () => {
    const rows = compareSchedules(256).filter((row) => row.name !== "known-batch");

    expect(rows).toHaveLength(4);
    expect(rows.every((row) => row.parity)).toBe(true);
  });

  it("given a known batch when comparing the linear list, heap, sort and grid then all four orders match", () => {
    const row = scenarioComparison("known-batch", 256);

    expect(row.sorted?.order).toEqual(row.linear.order);
    expect(row.heap.order).toEqual(row.linear.order);
    expect(row.grid?.order).toEqual(row.linear.order);
    expect(row.parity).toBe(true);
  });

  it("given the same comparison twice when running then counts and orders are identical", () => {
    expect(compareSchedules(128)).toEqual(compareSchedules(128));
  });
});
