import { expect, it } from "vitest";

import { proposeSocialRoute, smoothedEvidence } from "./social-routing.ts";

it("given 18 correct observations in 20 when estimating then smoothing yields 8636 basis points", () => {
  expect(smoothedEvidence(18, 20)).toBe(8636);
});

it("given two correct observations when evaluating an ambiguous family then the route remains a consultation", () => {
  expect(
    proposeSocialRoute({
      utterance: "Ela busca ouvir cada um.",
      evidence: "classified",
      allowPaid: true,
      stats: { correct: 2, observed: 2 },
    }),
  ).toMatchObject({ route: "consult", reason: "insufficient_sample" });
});

it("given an observed direct statement of a boundary when evaluating it then the exact candidate can act without a consultation", () => {
  expect(
    proposeSocialRoute({
      utterance: "Não me toque.",
      evidence: "classified",
      allowPaid: false,
    }),
  ).toMatchObject({ route: "exact", explicitBoundary: true });
});

it("given no observable evidence when evaluating silence then the result stays indeterminate", () => {
  expect(
    proposeSocialRoute({ utterance: "Silêncio.", evidence: "partial", allowPaid: true }),
  ).toMatchObject({ route: "abstain", reason: "unobserved" });
});
