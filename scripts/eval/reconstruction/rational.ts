/**
 * Exact rational arithmetic over BigInt for the RET-00 reconstruction oracle.
 *
 * The oracle never uses floating point: every mass, total-variation distance and
 * percentage is derived from integer numerators and denominators and converted
 * to text only for publication.
 */

/** Reduced fraction with a positive denominator. */
export interface Rational {
  readonly numerator: bigint;
  readonly denominator: bigint;
}

function greatestCommonDivisor(left: bigint, right: bigint): bigint {
  let a = left < 0n ? -left : left;
  let b = right < 0n ? -right : right;
  while (b !== 0n) {
    const remainder = a % b;
    a = b;
    b = remainder;
  }
  return a;
}

/** Builds a reduced fraction; a zero denominator is a programming error. */
export function rational(numerator: bigint, denominator = 1n): Rational {
  if (denominator === 0n) {
    throw new RangeError("denominator must not be zero");
  }
  const sign = denominator < 0n ? -1n : 1n;
  const divisor = greatestCommonDivisor(numerator, denominator);
  return {
    numerator: (numerator * sign) / divisor,
    denominator: (denominator * sign) / divisor,
  };
}

/** Exact sum of two fractions. */
export function addRational(left: Rational, right: Rational): Rational {
  return rational(
    left.numerator * right.denominator + right.numerator * left.denominator,
    left.denominator * right.denominator,
  );
}

/** Exact product of two fractions. */
export function multiplyRational(left: Rational, right: Rational): Rational {
  return rational(left.numerator * right.numerator, left.denominator * right.denominator);
}

/** Absolute difference of two fractions. */
export function absDifference(left: Rational, right: Rational): Rational {
  const numerator = left.numerator * right.denominator - right.numerator * left.denominator;
  return rational(numerator < 0n ? -numerator : numerator, left.denominator * right.denominator);
}

/** Sums fractions exactly, starting from zero. */
export function sumRationals(values: readonly Rational[]): Rational {
  let total = rational(0n, 1n);
  for (const value of values) {
    total = addRational(total, value);
  }
  return total;
}

/** Total variation distance over the union of the keys of both distributions. */
export function totalVariation(
  left: Readonly<Record<string, Rational>>,
  right: Readonly<Record<string, Rational>>,
): Rational {
  const keys = [...new Set([...Object.keys(left), ...Object.keys(right)])].sort();
  const zero = rational(0n, 1n);
  let distance = rational(0n, 1n);
  for (const key of keys) {
    distance = addRational(distance, absDifference(left[key] ?? zero, right[key] ?? zero));
  }
  return rational(distance.numerator, distance.denominator * 2n);
}

/** Canonical fraction text: `3/16`, or `1` when the denominator is one. */
export function formatRational(value: Rational): string {
  return value.denominator === 1n
    ? value.numerator.toString()
    : `${value.numerator.toString()}/${value.denominator.toString()}`;
}

function roundedScaled(value: Rational, fractionDigits: number): bigint {
  const negative = value.numerator < 0n;
  const magnitude = negative ? -value.numerator : value.numerator;
  const scale = 10n ** BigInt(fractionDigits);
  const numerator = magnitude * scale;
  const quotient = numerator / value.denominator;
  const remainder = numerator % value.denominator;
  const rounded = remainder * 2n >= value.denominator ? quotient + 1n : quotient;
  return negative ? -rounded : rounded;
}

/** Fixed-point decimal text with half-up rounding and no exponent notation. */
export function formatDecimal(value: Rational, fractionDigits: number): string {
  const scaled = roundedScaled(value, fractionDigits);
  const negative = scaled < 0n;
  const digits = (negative ? -scaled : scaled).toString().padStart(fractionDigits + 1, "0");
  if (fractionDigits === 0) {
    return `${negative ? "-" : ""}${digits}`;
  }
  const integer = digits.slice(0, digits.length - fractionDigits);
  const fraction = digits.slice(digits.length - fractionDigits);
  return `${negative ? "-" : ""}${integer}.${fraction}`;
}

/** Percentage text with the requested number of decimal places. */
export function formatPercent(value: Rational, fractionDigits: number): string {
  return `${formatDecimal(multiplyRational(value, rational(100n, 1n)), fractionDigits)}%`;
}

/** Exact binomial coefficient; arguments outside the triangle are an error. */
export function binomial(n: number, k: number): bigint {
  if (!Number.isInteger(n) || !Number.isInteger(k) || n < 0 || k < 0 || k > n) {
    throw new RangeError(`invalid binomial arguments: ${String(n)}, ${String(k)}`);
  }
  const smaller = Math.min(k, n - k);
  let result = 1n;
  for (let index = 1; index <= smaller; index += 1) {
    result = (result * BigInt(n - smaller + index)) / BigInt(index);
  }
  return result;
}
