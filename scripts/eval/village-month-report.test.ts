import { describe, expect, it } from "vitest";
import {
  matchesReference,
  verifyMonthGroup,
  spontaneousSeries,
  trialOrder,
} from "./village-month-report.ts";

describe("month equivalence classes and social opportunities (LAR-07)", () => {
  it("given a late wage and a retraction when running all equivalent cases then every read and resume is accounted for", () => {
    const result = verifyMonthGroup(true, true);
    expect(result).toMatchObject({
      size: 24,
      restores: 12,
      readers: 16,
      brokenReaders: 8,
      arrears: 1,
      late: true,
      delivered: true,
    });
  });

  it("given a request opportunity when the second family is free to decline then cash is conserved with or without a gift", () => {
    const series = spontaneousSeries();
    expect(series.runs).toHaveLength(16);
    expect(series.conserved).toBe(16);
    expect(series.voluntaryMeetings).toBe(series.acceptedInvitations);
  });
});

it("given the predeclared independent key when ordering a trial then all 96 cases occur once and the interventions interleave", () => {
  const order = trialOrder();
  expect(order).toEqual(trialOrder());
  expect(order.toSorted((a, b) => a - b)).toEqual(Array.from({ length: 96 }, (_, index) => index));
  expect(order.slice(0, 24).some((index) => index >= 48)).toBe(true);
  expect(order.slice(0, 24).some((index) => index < 48)).toBe(true);
});

it("given a changed reference when verifying a repeated experiment then the altered result is rejected even with a new runtime", () => {
  const result = { formatVersion: 1, balances: [2, 14], cost: { samples: 96 } };
  expect(matchesReference(result, '{"formatVersion":1,"balances":[2,14]}')).toBe(true);
  expect(matchesReference(result, '{"formatVersion":1,"balances":[3,13]}')).toBe(false);
  expect(matchesReference(result, '{"formatVersion":1}')).toBe(false);
});
