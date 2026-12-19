import { describe, expect, it } from "vitest";

import { philox4x32_10 } from "./philox.ts";

describe("Philox4x32-10 (TEM-02)", () => {
  it("given the all-zero counter and key when generating then the first word is the published 6627e8d5", () => {
    const output = philox4x32_10([0, 0, 0, 0], [0, 0]);

    expect(output[0].toString(16)).toBe("6627e8d5");
  });

  it("given the all-ones counter and key when generating then the first word is the published 408f276d", () => {
    const output = philox4x32_10(
      [0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff],
      [0xffffffff, 0xffffffff],
    );

    expect(output[0].toString(16)).toBe("408f276d");
  });
});
