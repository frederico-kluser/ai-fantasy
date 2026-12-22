import { expect, it } from "vitest";
import { observeVillageRelationships } from "./village-relationships.ts";

it("given a serialized history when replaying a late encounter then every control preserves the expected first divergence", () => {
  const report = observeVillageRelationships();
  expect(report.final).toBe(report.reopened);
  expect(report.cases).toMatchObject({
    correction: { at: 86401, priorEqual: true, otherEqual: true, version: null, trust: 2500 },
    witness: {
      at: 2764800,
      priorEqual: true,
      absent: false,
      present: true,
      trust: 2500,
      witnesses: [1, 2],
      agedConflict: false,
      agedReason: "NO_EVIDENCE",
    },
    receipt: { at: 86450, priorEqual: true, control: 2500, paid: 3000, duplicateEqual: true },
    choice: { forgiven: 2500, accepted: 2500, both: 3000, rejected: ["WAIT"] },
    mediation: { closed: ["WAIT"], permitted: ["WAIT", "ANSWER_MEDIATOR"] },
    author: { before: null, after: "REJECTED", private: true },
  });
});
