import { expect, it } from "vitest";

import * as config from "./config.ts";

it("given the social campaign when resolving the evaluation profile then it pins the requested model and accepted revision", () => {
  expect(config).toHaveProperty("SOCIAL_DECISION_PROFILE", {
    model: "google/gemini-decision-2",
    revisions: ["google/gemini-decision-2-20261215"],
  });
});
