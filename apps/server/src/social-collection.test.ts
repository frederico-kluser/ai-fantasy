import { expect, it } from "vitest";

import { SOCIAL_DECISION_PROFILE } from "./config.ts";
import { Secret } from "./secret.ts";
import { buildSocialEvaluation } from "./social-evaluation.ts";

it("given a pinned public catalog when loading evaluator metadata then only that decision model is returned", async () => {
  const publicCatalog = {
    data: [
      { id: SOCIAL_DECISION_PROFILE.model, canonical_slug: SOCIAL_DECISION_PROFILE.revisions[0] },
    ],
  };
  const config = {
    transport: { apiKey: new Secret("synthetic-provider-key"), timeoutMs: 400 },
    accessToken: "synthetic-evaluation-token",
    limits: { maxCalls: 2, budgetUsd: 0.02, reserveUsd: 0.01 },
    publicCatalog,
  };
  const { app } = await buildSocialEvaluation(config);
  const reply = await app.inject({ method: "GET", url: "/models?output_modalities=decisions" });
  const response: unknown = reply.json();
  await app.close();
  expect(response).toEqual(publicCatalog);
});
