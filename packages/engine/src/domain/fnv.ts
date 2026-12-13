/**
 * FNV-1a hashes over the UTF-8 bytes of a text (simulation-model §15). The
 * 32-bit one seeds the draw streams; the 64-bit one hashes the canonical state
 * after every step, so it works on four 16-bit limbs of plain numbers instead
 * of a `BigInt` per byte (the same result, many times faster). Neither is
 * cryptographic: they only make replays checkable.
 */
import { encodeUtf8 } from "./utf8.ts";

const FNV32_OFFSET_BASIS = 0x811c9dc5;
const FNV32_PRIME = 0x01000193;
/** The 64-bit offset basis 0xcbf29ce484222325, as 16-bit limbs from the lowest. */
const FNV64_OFFSET_LIMBS: readonly [number, number, number, number] = [
  0x2325, 0x8422, 0x9ce4, 0xcbf2,
];
/** The 64-bit prime is 2^40 + 0x1b3: this is its low part. */
const FNV64_PRIME_LOW = 0x1b3;
/** The 2^40 of the prime lands 8 bits into the third limb (40 = 32 + 8). */
const FNV64_PRIME_SHIFT = 8;
const LIMB_BITS = 16;
const LIMB_MASK = 0xffff;
const HEX_DIGITS_PER_LIMB = 4;

/**
 * FNV-1a, 32 bits, of the UTF-8 bytes of `text`.
 *
 * @returns an unsigned 32-bit integer.
 * @example
 * fnv1a32("foobar"); // 0xbf9cf968
 */
export function fnv1a32(text: string): number {
  let hash = FNV32_OFFSET_BASIS;
  for (const byte of encodeUtf8(text)) {
    hash = Math.imul(hash ^ byte, FNV32_PRIME);
  }
  return hash >>> 0;
}

/**
 * FNV-1a, 64 bits, of the UTF-8 bytes of `text`.
 *
 * @returns 16 lowercase hexadecimal digits.
 * @example
 * fnv1a64("foobar"); // "85944171f73967e8"
 */
export function fnv1a64(text: string): string {
  let [h0, h1, h2, h3] = FNV64_OFFSET_LIMBS;
  for (const byte of encodeUtf8(text)) {
    h0 ^= byte;
    // hash × (2^40 + 0x1b3) mod 2^64, limb by limb with the carries: each partial
    // sum stays below 2^27, so the bit operations see exact integers.
    const t0 = h0 * FNV64_PRIME_LOW;
    const t1 = h1 * FNV64_PRIME_LOW + (t0 >>> LIMB_BITS);
    const t2 = h2 * FNV64_PRIME_LOW + (h0 << FNV64_PRIME_SHIFT) + (t1 >>> LIMB_BITS);
    const t3 = h3 * FNV64_PRIME_LOW + (h1 << FNV64_PRIME_SHIFT) + (t2 >>> LIMB_BITS);
    h0 = t0 & LIMB_MASK;
    h1 = t1 & LIMB_MASK;
    h2 = t2 & LIMB_MASK;
    h3 = t3 & LIMB_MASK;
  }
  return [h3, h2, h1, h0]
    .map((limb) => limb.toString(16).padStart(HEX_DIGITS_PER_LIMB, "0"))
    .join("");
}
