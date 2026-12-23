//! Fixed-point -log of a quantile midpoint. The normalized mantissa is
//! 1 + f/2^64. Retain the upper half of f² at each historical truncation.
//! Multiply the logarithm by the scale in limbs to keep all rounding bits.
const LN_TWO: u64 = 12_786_308_645_202_655_659;
const SCALE: u64 = 10_000_000;
#[inline(always)]
fn high(a: u64, b: u64) -> u64 {
    ((u128::from(a) * u128::from(b)) >> 64) as u64
}
#[inline(never)]
pub(super) fn units(i: u32) -> u32 {
    let base = u64::from(2 * i + 1) << 39;
    let exponent = base.leading_zeros() + 1;
    let mut f = base.wrapping_shl(exponent);
    let mut fraction = 0;
    for _ in 0..48 {
        let (twice, carry) = f.overflowing_add(f);
        let (next, carry2) = twice.overflowing_add(high(f, f));
        let extra = u32::from(carry) + u32::from(carry2);
        fraction = (fraction << 1) | u64::from(extra != 0);
        f = if extra == 0 {
            next
        } else {
            (next >> 1) | (u64::from(extra == 2) << 63)
        };
    }
    let log = (u64::from(exponent) << 48) - fraction;
    let lo = log.wrapping_mul(LN_TWO);
    let hi = high(log, LN_TWO);
    let scaled = hi.wrapping_mul(SCALE).wrapping_add(high(lo, SCALE));
    let upper = high(hi, SCALE) + u64::from(scaled < high(lo, SCALE));
    let ceil = u32::from((scaled & ((1 << 48) - 1)) != 0 || lo.wrapping_mul(SCALE) != 0);
    ((upper << 16) | (scaled >> 48)) as u32 + ceil
}
