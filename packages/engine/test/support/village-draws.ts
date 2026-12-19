/**
 * Reference keys, addresses and helpers for the village draw tests (TEM-02).
 * The key and addresses are synthetic; the published Philox first words and the
 * reference file under eval/village/draws pin the generator.
 */
import type { Result } from "../../src/domain/result.ts";
import {
  claimDraw,
  drawAddress,
  drawVillage,
  emptyDrawLedger,
  encodeDrawAddress,
  DRAW_DOMAINS,
  type DrawAddress,
  type DrawClaim,
  type DrawKey,
  type DrawLedger,
  type DrawResult,
  type DrawSpec,
} from "../../src/village/draws.ts";
import type { PhiloxCounter } from "../../src/village/philox.ts";

/** The campaign key shared by the reference runs. */
export const DRAW_KEY: DrawKey = { low: 0x12345678, high: 0x9abcdef0 };

const BASE: Omit<DrawAddress, "version"> = {
  domain: "SHARED_SHOCK",
  purpose: 7,
  entity: 42,
  instant: 1000,
  cause: 3,
  position: 5,
};

/** The reference address used by the pinned draw vectors. */
export function baseAddress(): DrawAddress {
  return drawAddress(BASE);
}

/** The reference address with some fields replaced. */
export function addressWith(overrides: Partial<Omit<DrawAddress, "version">>): DrawAddress {
  return drawAddress({ ...BASE, ...overrides });
}

export function unwrap<T, E>(result: Result<T, E>): T {
  if (!result.ok) throw new Error(String(result.error));
  return result.value;
}

export function drawOrThrow(
  key: DrawKey,
  address: DrawAddress,
  spec: DrawSpec,
  limit?: number,
): DrawResult {
  return unwrap(drawVillage(key, address, spec, limit));
}

export function claimOrThrow(
  ledger: DrawLedger,
  key: DrawKey,
  address: DrawAddress,
  spec: DrawSpec,
  limit?: number,
): DrawClaim {
  return unwrap(claimDraw(ledger, key, address, spec, limit));
}

/** Addresses used to prove that the iteration order does not change the receipts. */
export function orderAddresses(): readonly DrawAddress[] {
  return [
    baseAddress(),
    addressWith({ domain: "DIRECT_CHOICE", entity: 43 }),
    addressWith({ domain: "PRIVATE_SEARCH", entity: 44, instant: 1001 }),
    addressWith({ domain: "SHARED_SHOCK", entity: 45, position: 0 }),
  ];
}

/** A shared rain draw of one basin and one day. */
export function rainAddress(): DrawAddress {
  return addressWith({
    domain: "SHARED_SHOCK",
    purpose: 1,
    entity: 7,
    instant: 86_400,
    cause: 0,
    position: 0,
  });
}

/** A private search attempt at the same basin, day and purpose. */
export function searchAddress(): DrawAddress {
  return addressWith({
    domain: "PRIVATE_SEARCH",
    purpose: 1,
    entity: 7,
    instant: 86_400,
    cause: 0,
    position: 0,
  });
}

/** A private decision of one paired run. */
export function decisionAddress(): DrawAddress {
  return addressWith({
    domain: "DIRECT_CHOICE",
    purpose: 2,
    entity: 9,
    instant: 86_400,
    cause: 1,
    position: 0,
  });
}

/** Claims every address in the given order from a fresh ledger. */
export function claimAll(
  key: DrawKey,
  addresses: readonly DrawAddress[],
  spec: DrawSpec,
): DrawLedger {
  let ledger = emptyDrawLedger();
  for (const address of addresses) {
    ledger = claimOrThrow(ledger, key, address, spec).ledger;
  }
  return ledger;
}

/** Addresses with every field at its maximum and at the neighbour below it. */
export function boundaryAddresses(): readonly DrawAddress[] {
  const variants: readonly Partial<Omit<DrawAddress, "version">>[] = [
    { purpose: 0, entity: 0, instant: 0, cause: 0, position: 0 },
    { purpose: 255 },
    { entity: 0xffffffff },
    { instant: 0xffffffff },
    { cause: 0xffffff },
    { position: 0xffff },
    { purpose: 254 },
    { entity: 0xfffffffe },
    { instant: 0xfffffffe },
    { cause: 0xfffffe },
    { position: 0xfffe },
    {
      purpose: 255,
      entity: 0xffffffff,
      instant: 0xffffffff,
      cause: 0xffffff,
      position: 0xffff,
    },
    ...DRAW_DOMAINS.map((domain) => ({ domain })),
  ];
  return variants.map((variant) => addressWith(variant));
}

/** Encoded counters of the boundary addresses at the first and last attempts. */
export function encodeBoundaries(): readonly PhiloxCounter[] {
  return boundaryAddresses().flatMap((address) => [
    unwrap(encodeDrawAddress(address, 0)),
    unwrap(encodeDrawAddress(address, 63)),
  ]);
}

/** Outcomes of consecutive positions at the same address. */
export function outcomesAtPositions(
  key: DrawKey,
  address: DrawAddress,
  spec: DrawSpec,
  count: number,
): readonly number[] {
  return Array.from(
    { length: count },
    (_, offset) => drawOrThrow(key, { ...address, position: offset }, spec).outcome,
  );
}

export const REJECTED_ADDRESS: DrawAddress = addressWith({
  purpose: 7,
  entity: 42,
  instant: 1000,
  cause: 3,
  position: 2,
});
export const REJECTED_BOUND = 1_073_741_825;
