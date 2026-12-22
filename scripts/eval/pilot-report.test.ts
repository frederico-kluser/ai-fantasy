import { describe, it, expect } from "vitest";
import { distribution, deriveLimits, reconcilePilot } from "./pilot-report.ts";
import { pilotPlan, profile, pilotHash } from "./pilot-plan.ts";

describe("the freezing rule of VIL-03", () => {
  it("given five paired deltas when measuring p95 then keep both tails and use sample variance", () => {
    expect(distribution([-1, 3, 0, 2, 1])).toEqual({
      mean: 1,
      p50: 1,
      p95: 3,
      min: -1,
      max: 3,
      variance: 2.5,
    });
    expect(() => distribution([2])).toThrow();
  });
  it("given the slowest density when setting limits then the registered floors and ceilings bind separately", () => {
    const slow = { mean: 6500, p95: 6800, delta: 3333, write: 1300, bytes: 20800000, view: 452 };
    const fast = { mean: 9, p95: 20, delta: -12, write: 40, bytes: 700, view: 90 };
    expect(deriveLimits(100, [slow, fast, fast, fast])).toEqual({
      population: 100,
      meanSec: 36,
      p95Sec: 42,
      diagnosticSec: 6,
      writeSec: 6,
      bytesMiB: 80,
      screenMs: 1810,
      combinedSec: 60,
      campaignMin: 50,
    });
    expect(deriveLimits(300, [fast, fast, fast, fast])).toMatchObject({
      meanSec: 45,
      p95Sec: 90,
      diagnosticSec: 1,
      writeSec: 18,
      bytesMiB: 16,
      screenMs: 500,
    });
    expect(() => deriveLimits(8, [fast, fast, fast, fast])).toThrow();
    expect(() => deriveLimits(300, [fast])).toThrow();
  });
  it("given a truncated capture or foreign study when computing limits then no freeze is issued", () => {
    const plan = { source: "design", mode: "pilot", profile, pilotHash, pairs: pilotPlan().pairs };
    expect(() => reconcilePilot([plan])).toThrow();
    expect(() => reconcilePilot([{ ...plan, mode: "confirmation" }])).toThrow();
    expect(() => reconcilePilot([{ ...plan, pilotHash: "skipped" }])).toThrow();
  });
});
