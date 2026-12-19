import { describe, expect, it } from "vitest";

import {
  claimDraw,
  drawAddress,
  drawVillage,
  emptyDrawLedger,
  encodeDrawAddress,
  MAX_DRAW_ATTEMPTS,
} from "./draws.ts";
import {
  addressWith,
  baseAddress,
  boundaryAddresses,
  claimAll,
  claimOrThrow,
  decisionAddress,
  DRAW_KEY,
  drawOrThrow,
  encodeBoundaries,
  orderAddresses,
  outcomesAtPositions,
  rainAddress,
  REJECTED_ADDRESS,
  REJECTED_BOUND,
  searchAddress,
  unwrap,
} from "../../test/support/village-draws.ts";

describe("addressed village draws (TEM-02)", () => {
  it("given boundary addresses and attempts when encoding then every counter is distinct", () => {
    const counters = encodeBoundaries();
    const keys = counters.map((counter) => counter.join(":"));

    expect(boundaryAddresses().length).toBeGreaterThan(16);
    expect(new Set(keys).size).toBe(counters.length);
  });

  it.each([
    ["a purpose above 255", { purpose: 256 }],
    ["an entity at 2^32", { entity: 4_294_967_296 }],
    ["an instant at 2^32", { instant: 4_294_967_296 }],
    ["a cause above 2^24 − 1", { cause: 16_777_216 }],
    ["a position above 65535", { position: 65_536 }],
  ])("given %s when encoding then it is ADDRESS_OVERFLOW", (_label, override) => {
    expect(encodeDrawAddress(addressWith(override))).toEqual({
      ok: false,
      error: "ADDRESS_OVERFLOW",
    });
  });

  it("given a future address version when encoding then it is UNSUPPORTED_ADDRESS_VERSION", () => {
    expect(encodeDrawAddress({ ...baseAddress(), version: 2 })).toEqual({
      ok: false,
      error: "UNSUPPORTED_ADDRESS_VERSION",
    });
  });

  it("given attempt 64 when encoding then it is ADDRESS_OVERFLOW", () => {
    expect(encodeDrawAddress(baseAddress(), MAX_DRAW_ATTEMPTS)).toEqual({
      ok: false,
      error: "ADDRESS_OVERFLOW",
    });
  });

  it("given a non-integer field when encoding then it is INVALID_ADDRESS", () => {
    expect(encodeDrawAddress(addressWith({ purpose: 1.5 }))).toEqual({
      ok: false,
      error: "INVALID_ADDRESS",
    });
  });

  it("given the reference key and address when drawing bound 10 then the known vector is reproduced", () => {
    const result = drawOrThrow(DRAW_KEY, baseAddress(), { kind: "UNIFORM", bound: 10 });

    expect(result).toEqual({
      outcome: 8,
      receipt: {
        key: DRAW_KEY,
        address: baseAddress(),
        spec: { kind: "UNIFORM", bound: 10 },
        rejectionLimit: 64,
        attempt: 0,
        ceiling: 4_294_967_290,
        value: 122_614_068,
        outcome: 8,
        support: { kind: "UNIFORM", count: 10 },
        mass: 10,
        nextAddress: addressWith({ position: 6 }),
      },
    });
  });

  it("given a weighted spec with zero weights when drawing then the outcome is in the support and the mass is exact", () => {
    const result = drawOrThrow(DRAW_KEY, baseAddress(), {
      kind: "WEIGHTED",
      weights: [0, 3, 0, 5],
    });

    expect(result).toMatchObject({
      outcome: 3,
      receipt: {
        mass: 8,
        support: { kind: "WEIGHTED", indices: [1, 3] },
        spec: { kind: "WEIGHTED", weights: [0, 3, 0, 5] },
      },
    });
  });

  it("given many weighted draws when collecting outcomes then no zero-weight option appears", () => {
    const outcomes = outcomesAtPositions(
      DRAW_KEY,
      baseAddress(),
      { kind: "WEIGHTED", weights: [0, 3, 0, 5] },
      128,
    );

    expect(outcomes.every((outcome) => outcome === 1 || outcome === 3)).toBe(true);
  });

  it("given the same addresses drawn in opposite order then the ledgers are equal and canonically sorted", () => {
    const spec = { kind: "UNIFORM", bound: 100 } as const;
    const forward = claimAll(DRAW_KEY, orderAddresses(), spec);
    const backward = claimAll(DRAW_KEY, [...orderAddresses()].reverse(), spec);

    expect(backward).toEqual(forward);
    expect(forward.receipts.length).toBe(orderAddresses().length);
  });

  it("given the same address read twice without claiming then the receipts are identical", () => {
    const spec = { kind: "UNIFORM", bound: 100 } as const;

    expect(drawVillage(DRAW_KEY, baseAddress(), spec)).toEqual(
      drawVillage(DRAW_KEY, baseAddress(), spec),
    );
  });

  it("given a passive read and a private search when comparing the shared rain then it is unchanged", () => {
    const spec = { kind: "UNIFORM", bound: 100 } as const;
    const world = claimOrThrow(emptyDrawLedger(), DRAW_KEY, rainAddress(), spec);
    const preview = drawOrThrow(DRAW_KEY, rainAddress(), spec);
    const search = claimOrThrow(emptyDrawLedger(), DRAW_KEY, searchAddress(), spec);
    const after = claimOrThrow(world.ledger, DRAW_KEY, rainAddress(), spec);
    const repeatSearch = claimOrThrow(search.ledger, DRAW_KEY, searchAddress(), spec);

    expect(preview.receipt).toEqual(world.receipt);
    expect(search.ledger.receipts).toHaveLength(1);
    expect(repeatSearch.first).toBe(false);
    expect(repeatSearch.ledger).toEqual(search.ledger);
    expect(after.receipt).toEqual(world.receipt);
    expect(after.ledger).toEqual(world.ledger);
  });

  it("given two paired runs with the same key when only a private decision differs then the shared rain is identical", () => {
    const spec = { kind: "UNIFORM", bound: 100 } as const;
    const firstRain = drawOrThrow(DRAW_KEY, rainAddress(), spec);
    const firstDecision = drawOrThrow(DRAW_KEY, decisionAddress(), spec);
    const secondDecision = drawOrThrow(
      DRAW_KEY,
      addressWith({ domain: "DIRECT_CHOICE", entity: 10, cause: 2, purpose: 2 }),
      spec,
    );
    const secondRain = drawOrThrow(DRAW_KEY, rainAddress(), spec);

    expect(secondRain).toEqual(firstRain);
    expect([firstDecision.receipt.address.domain, secondDecision.receipt.address.domain]).toEqual([
      "DIRECT_CHOICE",
      "DIRECT_CHOICE",
    ]);
  });

  it("given a branch with a reading, a private search and a rejected proposal when comparing the rain then it is unchanged", () => {
    const spec = { kind: "UNIFORM", bound: 100 } as const;
    const common = claimOrThrow(emptyDrawLedger(), DRAW_KEY, rainAddress(), spec);
    const reading = drawOrThrow(DRAW_KEY, rainAddress(), spec);
    const branch = claimOrThrow(emptyDrawLedger(), DRAW_KEY, searchAddress(), spec);
    const rejected = drawVillage(DRAW_KEY, { ...rainAddress(), version: 2 }, spec);
    const after = drawOrThrow(DRAW_KEY, rainAddress(), spec);

    expect(rejected).toEqual({ ok: false, error: "UNSUPPORTED_ADDRESS_VERSION" });
    expect(reading.receipt).toEqual(common.receipt);
    expect(after.receipt).toEqual(common.receipt);
    expect(branch.ledger.receipts).toHaveLength(1);
  });

  it("given an address whose first word is rejected when the limit is one then it is REJECTION_LIMIT_EXCEEDED", () => {
    expect(
      drawVillage(DRAW_KEY, REJECTED_ADDRESS, { kind: "UNIFORM", bound: REJECTED_BOUND }, 1),
    ).toEqual({ ok: false, error: "REJECTION_LIMIT_EXCEEDED" });
  });

  it("given the same rejected address when drawing with the protocol limit then it succeeds after the rejections", () => {
    const result = drawOrThrow(DRAW_KEY, REJECTED_ADDRESS, {
      kind: "UNIFORM",
      bound: REJECTED_BOUND,
    });

    expect(result).toMatchObject({
      outcome: 213_318_415,
      receipt: { attempt: 2, value: 213_318_415, ceiling: 3_221_225_475 },
    });
  });

  it.each([
    ["a zero bound", { kind: "UNIFORM", bound: 0 } as const, "INVALID_BOUND"],
    ["a bound above 2^31", { kind: "UNIFORM", bound: 2_147_483_649 } as const, "INVALID_BOUND"],
    ["all-zero weights", { kind: "WEIGHTED", weights: [0, 0] } as const, "INVALID_WEIGHTS"],
    ["a negative weight", { kind: "WEIGHTED", weights: [1, -1] } as const, "INVALID_WEIGHTS"],
    [
      "weights above 2^31",
      { kind: "WEIGHTED", weights: [2_147_483_649] } as const,
      "INVALID_WEIGHTS",
    ],
  ])("given %s when drawing then it is a typed error", (_label, spec, error) => {
    expect(drawVillage(DRAW_KEY, baseAddress(), spec)).toEqual({ ok: false, error });
  });

  it("given a rejection limit outside 1..64 when drawing then it is INVALID_REJECTION_LIMIT", () => {
    expect(drawVillage(DRAW_KEY, baseAddress(), { kind: "UNIFORM", bound: 10 }, 65)).toEqual({
      ok: false,
      error: "INVALID_REJECTION_LIMIT",
    });
  });

  it("given the maximum position when drawing then nextAddress is null", () => {
    const result = drawOrThrow(DRAW_KEY, addressWith({ position: 65_535 }), {
      kind: "UNIFORM",
      bound: 10,
    });

    expect(result.receipt.nextAddress).toBeNull();
  });

  it("given the same address and request when claiming twice then the second claim repeats the receipt", () => {
    const claimed = claimOrThrow(emptyDrawLedger(), DRAW_KEY, baseAddress(), {
      kind: "UNIFORM",
      bound: 10,
    });
    const again = claimOrThrow(claimed.ledger, DRAW_KEY, baseAddress(), {
      kind: "UNIFORM",
      bound: 10,
    });

    expect(again.first).toBe(false);
    expect(again.receipt).toEqual(claimed.receipt);
    expect(again.ledger).toEqual(claimed.ledger);
  });

  it("given the same address with a different bound when claiming again then it is DRAW_CONFLICT", () => {
    const claimed = claimOrThrow(emptyDrawLedger(), DRAW_KEY, baseAddress(), {
      kind: "UNIFORM",
      bound: 10,
    });
    const conflict = claimDraw(claimed.ledger, DRAW_KEY, baseAddress(), {
      kind: "UNIFORM",
      bound: 11,
    });

    expect(conflict).toEqual({ ok: false, error: "DRAW_CONFLICT" });
  });

  it("given a draw address built with the current version when encoding then it matches the explicit literal", () => {
    const address = drawAddress({
      domain: "SHARED_SHOCK",
      purpose: 7,
      entity: 42,
      instant: 1000,
      cause: 3,
      position: 5,
    });
    const encoded = unwrap(encodeDrawAddress(address));

    expect(encoded).toEqual([1_073_743_104, 0x00000307, 42, 1000]);
  });
});
