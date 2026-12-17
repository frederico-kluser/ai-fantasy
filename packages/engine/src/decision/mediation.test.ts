import { expect, it } from "vitest";

import { toBp } from "../domain/bp.ts";
import { mediationAdjustment, mediationOpportunity } from "./mediation.ts";

const observed = {
  tension: toBp(8000),
  relationship: toBp(6000),
  opportunity: toBp(7000),
  perceivedSafety: toBp(5000),
  selfControl: toBp(4000),
};

it("given known social factors when calculating mediation then the integer rubric yields 6400", () => {
  expect(mediationOpportunity(observed)).toBe(6400);
});

it("given the proposed mediation rubric when converting to utility then the term is 280", () => {
  expect(mediationAdjustment(observed)).toBe(280);
});

function uniform(value: number) {
  const bp = toBp(value);
  return { tension: bp, relationship: bp, opportunity: bp, perceivedSafety: bp, selfControl: bp };
}

it("given the extremes of the evidence scale when comparing interventions then the utility remains bounded", () => {
  expect([mediationAdjustment(uniform(0)), mediationAdjustment(uniform(10000))]).toEqual([
    -1000, 1000,
  ]);
});
