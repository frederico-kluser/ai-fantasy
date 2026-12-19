import { readFileSync } from "node:fs";

import { describe, expect, it } from "vitest";

import {
  checkReference,
  countAddressMismatches,
  countDrawMismatches,
  countPhiloxMismatches,
} from "./village-draws-oracle.ts";

const reference: unknown = JSON.parse(
  readFileSync(new URL("../../eval/village/draws/reference.json", import.meta.url), "utf8"),
);

describe("village draw reference vectors (TEM-02)", () => {
  it("given the published Random123 vectors and the reference draws when checking then every vector matches", () => {
    expect(checkReference(reference)).toEqual([]);
  });

  it("given 4096 deterministic Philox inputs when comparing with the BigInt oracle then there is no mismatch", () => {
    expect(countPhiloxMismatches(4096)).toBe(0);
  });

  it("given 2048 deterministic addresses when comparing the encoder with the BigInt layout then there is no mismatch", () => {
    expect(countAddressMismatches(2048)).toBe(0);
  });

  it("given 1024 deterministic draws when comparing with the BigInt oracle then there is no mismatch", () => {
    expect(countDrawMismatches(1024)).toBe(0);
  });
});
