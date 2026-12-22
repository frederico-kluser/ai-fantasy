import { describe, expect, it } from "vitest";

import { observeFamily } from "./village-family.ts";

describe("village family scenario (VID-04)", () => {
  it("given siblings in two homes when one moves then only the requested roles change", () => {
    const observed = observeFamily();
    expect(observed.before).toMatchObject({
      parents: [0, 1],
      adopters: [4],
      legalParents: [4],
      caregivers: [5],
      housemates: [0],
    });
    expect(observed.after).toMatchObject({
      parents: [0, 1],
      adopters: [4],
      legalParents: [4],
      caregivers: [4],
      housemates: [4],
    });
    expect(observed.sibling).toMatchObject({ parents: [0, 1], housemates: [1] });
    expect(observed.sameVariation).toBe(true);
  });

  it("given an impossible cycle when reopening the last valid history then draws and hashes repeat", () => {
    const observed = observeFamily();
    expect(observed.rejection).toMatchObject({ code: "FAMILY_CYCLE" });
    expect(observed.continuous).toBe(observed.reopened);
    expect(observed).toEqual(observeFamily());
  });
});
