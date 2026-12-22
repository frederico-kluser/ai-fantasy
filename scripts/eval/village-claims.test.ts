import { describe, expect, it } from "vitest";

import { observeVillageClaims } from "./village-claims.ts";

describe("private retraction in E1 (PSI-02)", () => {
  it("given ten copies and two siblings when only B receives the retraction then its sole support is withdrawn at the cut", () => {
    const report = observeVillageClaims();
    expect(report).toMatchObject({
      copies: 10,
      roots: 1,
      supportBefore: 5200,
      originalVersion: 1,
      withoutDelivery: { b: 1, c: 1 },
      withDelivery: { b: null, c: 1 },
      sameOccurrence: true,
      sameUninformedSibling: true,
    });
  });

  it("given a saved day fifteen prefix when resuming with the same deliveries then the result is reproducible", () => {
    const report = observeVillageClaims();
    expect(report.restoredTarget).toBe(1);
    expect(report.restoredPrefix).toEqual(report.savedPrefix);
    expect(report.continuous).toEqual(report.reopened);
    expect(report).toEqual(observeVillageClaims());
  });
});
