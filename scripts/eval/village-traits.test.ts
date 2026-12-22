import { describe, expect, it } from "vitest";

import { observeFormation } from "./village-traits.ts";

describe("PSI-04 childhood controls", () => {
  it("given siblings raised apart when both grow up then access to teaching is independent of inheritance", () => {
    const result = observeFormation();
    expect(result.sameVariation).toBe(true);
    expect(result.taught).toMatchObject({ fixed: 500, tendency: 0 });
    expect(result.untaught).toMatchObject({ fixed: 0, tendency: 0 });
    expect(result.sibling).toMatchObject({ fixed: 0, tendency: 0 });
    expect(result.sameEnvironment.first).not.toBe(result.sameEnvironment.second);
  });

  it("given two full days of lessons when the thirtieth qualifying exercise is removed then empathy stays at zero", () => {
    expect(observeFormation()).toMatchObject({ threshold: { at29: 0, at30: 500 } });
  });

  it("given a saved childhood journal when rebuilding the household and continuing then both hashes match", () => {
    const result = observeFormation();
    expect(result.saved).toBe(result.rebuilt);
    expect(result.continuous).toBe(result.reopened);
    expect(result.firstDivergence).toBeNull();
  });
});
