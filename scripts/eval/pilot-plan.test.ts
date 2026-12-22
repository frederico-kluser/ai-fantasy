import { describe, expect, it } from "vitest";
import {
  pilotPlan,
  requirePilot,
  requireMeasurements,
  reserveBlocks,
  type Cell,
} from "./pilot-plan.ts";

describe("VIL-03 preregistration", () => {
  const plan = pilotPlan();
  const sample = { population: 100, density: "FAIR", key: { low: 772100, high: 7703 } } as const;
  const evidence = plan.pairs.map(({ id }) => ({
    id,
    status: "completed",
    ms: 120,
    source: "pilot",
  }));

  it("given twelve openings when alternating the five rounds then all sixty pairs are present and balanced", () => {
    expect(plan.pairs).toHaveLength(60);
    expect(new Set(plan.pairs.map((row) => row.id)).size).toBe(60);
    expect(plan.pairs.filter((row) => row.diagnosticFirst)).toHaveLength(30);
    expect(new Set(plan.pairs.map((row) => row.cell.key.low)).size).toBe(12);
    expect(plan.pairs[12]?.cell).toEqual(plan.pairs[1]?.cell);
    expect(plan.pairs[12]?.diagnosticFirst).not.toBe(plan.pairs[1]?.diagnosticFirst);
    expect(requireMeasurements(evidence)).toBe(true);
  });
  it("given excluded families when classifying the blocks then warmup, pilot and reserve are disjoint", () => {
    const low = (cell: Cell) => cell.key.low;
    const warm = plan.warmups.map(low);
    const reserved = reserveBlocks().map(low);
    expect(new Set([...warm, ...reserved, ...plan.cells.map(low)]).size).toBe(24 + reserved.length);
    expect(reserved.length).toBeGreaterThanOrEqual(12);
    expect(requirePilot(sample)).toBe(true);
    expect(() => requirePilot(plan.warmups[0])).toThrow(/PILOT/);
    expect(() => requirePilot(reserveBlocks()[0])).toThrow(/PILOT/);
  });
  it("given a conversation scene or a confirming sample when calibrating then neither changes the targets", () => {
    expect(() => requirePilot({ ...sample, population: 8 })).toThrow(/PILOT/);
    expect(() =>
      requireMeasurements(evidence.map((row) => ({ ...row, source: "confirmation" }))),
    ).toThrow();
  });
  it("given an expired pair when omitted, duplicated or relabelled then the incomplete run stays blocked", () => {
    const others = evidence.slice(1);
    expect(() => requireMeasurements(others)).toThrow();
    expect(() => requireMeasurements([...others, evidence[1]])).toThrow();
    expect(() => requireMeasurements([{ ...evidence[0], ms: 180001 }, ...others])).toThrow();
    expect(() =>
      requireMeasurements([{ ...evidence[0], status: "censored-deadline" }, ...others]),
    ).toThrow();
  });
});
