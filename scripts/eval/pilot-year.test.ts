import { beforeAll, describe, expect, it } from "vitest";
import { advancePilot, replayPilot, type AnnualSample } from "./pilot-year.ts";

describe("VIL-03 annual observer", () => {
  const cell = { population: 100, density: "CRISIS", key: { low: 2241, high: 1 } } as const;
  let normal: AnnualSample;
  beforeAll(() => {
    normal = advancePilot(cell, false);
  });

  it("given a closed horizon when the observer is attached then state and all commitments remain identical", () => {
    const diagnostic = advancePilot(cell, true);
    expect(diagnostic.proof).toEqual(normal.proof);
    expect(diagnostic.decisions).toBeGreaterThan(0);
    expect(normal.decisions).toBe(0);
    expect(diagnostic.proof.turns).toBe(36010);
    expect(diagnostic.proof.deaths).toBe(2);
    expect(diagnostic.frames.map(({ day }) => day)).toEqual([181, 365]);
  });
  it("given verified archive frames when continuing the June branch then the remaining 184 days match", () => {
    const restored = structuredClone(normal.frames.map((frame) => frame.state));
    expect(replayPilot(normal, restored).days).toBe(184);
  });
  it("given a corrupt branch or a swapped checkpoint when reopening then no day can be committed", () => {
    const states = normal.frames.map((frame) => frame.state);
    expect(() => replayPilot(normal, [{}, states[1]])).toThrow(/BOUNDARY/);
    expect(() => replayPilot(normal, states.reverse())).toThrow(/BOUNDARY/);
  });
});
