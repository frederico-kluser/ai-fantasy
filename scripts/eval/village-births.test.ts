import { describe, expect, it } from "vitest";
import { observeVillageBirths, observeNaturalBirths } from "./village-births.ts";

describe("reopening a household during a move (VID-05)", () => {
  it("given a move and loss when reopening across birth then there is one new resident and a visible need", () => {
    const report = observeVillageBirths();
    expect(report).toMatchObject({
      initialResidents: 8,
      finalResidents: 9,
      births: 1,
      child: 8,
      household: 1,
      unassigned: 80,
      divergence: null,
    });
    expect(report.reopened).toBe(report.final);
    expect(report).toEqual(observeVillageBirths());
  });
  it("given four eligible opportunities when the natural control finishes then each active case has one outcome draw", () => {
    const sample = observeNaturalBirths();
    expect(sample.startDraws).toBe(4);
    expect(sample.outcomeDraws).toBe(sample.started);
    expect(sample).toEqual(observeNaturalBirths());
  });
});
