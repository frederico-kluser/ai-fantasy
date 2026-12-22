import { describe, expect, it } from "vitest";

import { observeVillageEmotions } from "./village-emotions.ts";

describe("private emotions through a household night (PSI-03)", () => {
  it("given a fear before sleep when reopening through an intermediate cut then body and private recovery agree", () => {
    const proof = observeVillageEmotions();

    expect(proof).toMatchObject({
      begin: 28800,
      end: 39600,
      fearBefore: 9000,
      fearAfter: 5000,
      sameBody: true,
      signalBefore: { tension: "TENSE" },
      elapsed: 10800,
    });
    expect(proof.savedCut).toBe(32707);
    expect(proof.savedPrefix).toBe(proof.rebuiltPrefix);
    expect(proof.continuous).toBe(proof.reopened);
    expect(proof).toEqual(observeVillageEmotions());
  });

  it("given one day measured as two halves when comparing formats then the actual legacy replay keeps the old difference", () => {
    const proof = observeVillageEmotions();

    expect(proof.justice).toEqual({
      village: { day: 900, halves: 900 },
      legacy: { day: 900, halves: 1000 },
    });
  });
});
