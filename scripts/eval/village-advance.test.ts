import { describe, expect, it } from "vitest";

import { compareMonth } from "./village-advance.ts";

describe("village advance scenario (TEM-05)", () => {
  it("given a month with meals, salaries, charges and passive counters when comparing partitions and the short-step reference then every state, history and next wake matches", () => {
    const rows = compareMonth();

    expect(rows.map((row) => row.name)).toEqual([
      "continuous",
      "four-per-day",
      "odd-cuts",
      "short-step-1s",
    ]);
    expect(rows.every((row) => row.parity)).toBe(true);
    expect(rows.every((row) => row.hash === rows[0]?.hash)).toBe(true);
    expect(rows.every((row) => row.crossings > 0 && row.effects > 0 && row.processed > 0)).toBe(
      true,
    );
  });

  it("given the same month scenario twice when running then every hash, count and parity matches", () => {
    expect(compareMonth()).toEqual(compareMonth());
  });
});
