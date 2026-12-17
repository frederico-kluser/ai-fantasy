import { expect, it } from "vitest";

import {
  compareSocialRoutes,
  type ArchivedCell,
  type RoutingCase,
} from "./compare-social-routing.ts";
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

it("given a hypothetical approved and supported cue when evaluating then the table routes it deterministically", () => {
  expect(
    proposeSocialRoute({
      utterance: "A testemunha pede que falem um de cada vez.",
      evidence: "classified",
      stats: { correct: 20, observed: 20 },
      allowPaid: false,
      tableApproved: true,
    }),
  ).toEqual({ route: "table", attitude: "mediacao", probabilityBp: 9545 });
});

it("given approval is missing when evaluating a supported cue without a paid budget then it abstains", () => {
  expect(
    proposeSocialRoute({
      utterance: "A testemunha pede que falem um de cada vez.",
      evidence: "classified",
      stats: { correct: 20, observed: 20 },
      allowPaid: false,
    }),
  ).toEqual({ route: "abstain", reason: "budget" });
});

function story(id: string): RoutingCase {
  return {
    id,
    state: { trecho: "Ela diz “Não me toque”." },
    expected: { atitude: "limite", limite_explicito: true },
  };
}

function cell(rep: number): ArchivedCell {
  return {
    caseId: "S08-c01",
    rep,
    status: "ok",
    costUsd: 0.0001,
    inputTokens: 1000,
    answers: {
      atitude: { choice: "limite" },
      limite_explicito: { noul: 0.98 },
    },
  };
}

it("given one question settled by an exact rule when comparing routes then the other questions keep the paid call in the denominator", () => {
  expect(
    compareSocialRoutes([story("S08-d01")], [story("S08-c01")], [cell(0), cell(1)]),
  ).toMatchObject({
    exactBoundary: { applicable: 1, correct: 1 },
    decision2: { calls: 2, missingDistributions: 2, costUsd: 0.0002 },
    promotedFamilies: [],
    physicalCallsAvoided: 0,
  });
});
