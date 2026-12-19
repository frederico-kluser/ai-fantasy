/**
 * Philox4x32-10, the counter-based generator behind the village draws (TEM-02,
 * ADR 0035; Random123, Salmon et al.). The 128-bit counter and 64-bit key are
 * plain unsigned 32-bit words; every multiplication is split into 16-bit halves
 * so the product never leaves the exact integer range of the engine.
 */

/** A 128-bit counter as four unsigned 32-bit words (the first word is output first). */
export type PhiloxCounter = readonly [number, number, number, number];

/** The 64-bit campaign key as two unsigned 32-bit words. */
export type PhiloxKey = readonly [number, number];

/** The four unsigned 32-bit outputs of one Philox4x32-10 call. */
export type PhiloxOutput = readonly [number, number, number, number];

/** Philox4x32 multiplier M0. */
const MULTIPLIER_0 = 0xd2511f53;
/** Philox4x32 multiplier M1. */
const MULTIPLIER_1 = 0xcd9e8d57;
/** Weyl constant W0 added to the first key word each round. */
const WEYL_0 = 0x9e3779b9;
/** Weyl constant W1 added to the second key word each round. */
const WEYL_1 = 0xbb67ae85;
/** Rounds of Philox4x32-10. */
const ROUNDS = 10;
/** Mask of the low 16 bits. */
const LOW_16 = 0xffff;

/**
 * The high and low 32 bits of `a × b` for unsigned 32-bit words, computed with
 * 16-bit halves: every partial product and sum stays below 2^53.
 */
function mulHiLo(a: number, b: number): readonly [number, number] {
  const aLow = a & LOW_16;
  const aHigh = a >>> 16;
  const bLow = b & LOW_16;
  const bHigh = b >>> 16;
  const p0 = aLow * bLow;
  const p1 = aLow * bHigh;
  const p2 = aHigh * bLow;
  const p3 = aHigh * bHigh;
  const middle = (p0 >>> 16) + (p1 & LOW_16) + (p2 & LOW_16);
  const low = ((middle << 16) | (p0 & LOW_16)) >>> 0;
  const high = (p3 + (p1 >>> 16) + (p2 >>> 16) + (middle >>> 16)) >>> 0;
  return [high, low];
}

/** One Philox round: two multiplications, the XOR with the key and the word shuffle. */
function philoxRound(counter: PhiloxCounter, key: PhiloxKey): PhiloxCounter {
  const [high0, low0] = mulHiLo(MULTIPLIER_0, counter[0]);
  const [high1, low1] = mulHiLo(MULTIPLIER_1, counter[2]);
  return [(high1 ^ counter[1] ^ key[0]) >>> 0, low1, (high0 ^ counter[3] ^ key[1]) >>> 0, low0];
}

/**
 * Philox4x32-10 over a 128-bit counter and a 64-bit key.
 *
 * @example
 * philox4x32_10([0, 0, 0, 0], [0, 0])[0]; // 0x6627e8d5
 * @example
 * philox4x32_10([0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff], [0xffffffff, 0xffffffff])[0]; // 0x408f276d
 */
export function philox4x32_10(counter: PhiloxCounter, key: PhiloxKey): PhiloxOutput {
  let c0 = counter[0] >>> 0;
  let c1 = counter[1] >>> 0;
  let c2 = counter[2] >>> 0;
  let c3 = counter[3] >>> 0;
  let k0 = key[0] >>> 0;
  let k1 = key[1] >>> 0;
  for (let round = 0; round < ROUNDS; round += 1) {
    [c0, c1, c2, c3] = philoxRound([c0, c1, c2, c3], [k0, k1]);
    k0 = (k0 + WEYL_0) >>> 0;
    k1 = (k1 + WEYL_1) >>> 0;
  }
  return [c0, c1, c2, c3];
}
