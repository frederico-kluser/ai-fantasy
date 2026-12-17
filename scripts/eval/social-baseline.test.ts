import assert from "node:assert/strict";

import { expect, it } from "vitest";

import { socialBaseline } from "./social-baseline.ts";
import { buildSocialPlan } from "./social-plan.ts";
import { runSocialPair } from "./social-run.ts";

it("given a symbolic pair when reporting the baseline then outcomes and replay coverage are visible", () => {
  const job = buildSocialPlan(1, 11).find(({ family }) => family === "S02");
  assert(job !== undefined, "need the reunion");
  const report = socialBaseline([runSocialPair(job)]);
  expect(report).toContain("| S02 | 1 |");
});
