/**
 * Binary reflection control of R14 and ROADMAP E3: independent, permutable
 * daily opportunities with initial probability 1/2. With r reflections still
 * required in n days, the conditional chance today is r/n only because the
 * remaining days are interchangeable.
 */
import { contractError, type Attempt } from "./outcome.ts";
import {
  addRational,
  binomial,
  formatDecimal,
  formatRational,
  multiplyRational,
  rational,
  type Rational,
} from "./rational.ts";

/** Number of days and paths of the published one-to-nine-day check. */
export const MAX_BINARY_PATH_DAYS = 9;

/** Seed state of the deterministic support check (xorshift64, never a claim of quality). */
export const REFLECTION_SEED = "0x9e3779b97f4a7c15";

const MASK64 = (1n << 64n) - 1n;

function nextDrawState(state: bigint): bigint {
  let value = state & MASK64;
  value ^= (value << 13n) & MASK64;
  value ^= value >> 7n;
  value ^= (value << 17n) & MASK64;
  return value & MASK64;
}

function countOnes(path: string): number {
  let total = 0;
  for (const bit of path) {
    if (bit === "1") total += 1;
  }
  return total;
}

/** All binary strings of length `days`, in lexicographic order (0 before 1). */
export function binaryPaths(days: number): readonly string[] {
  if (!Number.isInteger(days) || days < 1) {
    throw new RangeError(`invalid binary path length: ${String(days)}`);
  }
  const paths: string[] = [];
  const total = 2 ** days;
  for (let value = 0; value < total; value += 1) {
    paths.push(value.toString(2).padStart(days, "0"));
  }
  return paths;
}

/** Conditional probability of a concrete path given its number of successes. */
export function binaryPathProbability(path: string): Rational {
  if (path.length === 0 || !/^[01]+$/.test(path)) {
    throw new RangeError(`invalid binary path: ${path}`);
  }
  let remaining = BigInt(countOnes(path));
  let days = BigInt(path.length);
  let probability = rational(1n, 1n);
  for (const bit of path) {
    if (bit === "1") {
      probability = multiplyRational(probability, rational(remaining, days));
      remaining -= 1n;
    } else {
      probability = multiplyRational(probability, rational(days - remaining, days));
    }
    days -= 1n;
  }
  return probability;
}

/** One class of paths with the same length and required number of successes. */
export interface BinaryPathClass {
  readonly days: number;
  readonly required: number;
  readonly paths: number;
  readonly pathProbability: string;
}

/** Summary of the exhaustive check of lengths one to nine. */
export interface BinaryReflectionReport {
  readonly totalPaths: number;
  readonly perDay: readonly { readonly days: number; readonly paths: number }[];
  readonly classCount: number;
  readonly classes: readonly BinaryPathClass[];
  readonly allPathsInverseBinomial: boolean;
  readonly allClassSumsOne: boolean;
}

function inverseBinomialProbability(days: number, required: number): Rational {
  return rational(1n, binomial(days, required));
}

interface PathClassCheck {
  readonly record: BinaryPathClass;
  readonly inverseOk: boolean;
  readonly sumOk: boolean;
}

function checkPathClass(days: number, paths: readonly string[], required: number): PathClassCheck {
  const inClass = paths.filter((path) => countOnes(path) === required);
  const expected = inverseBinomialProbability(days, required);
  let classMass = rational(0n, 1n);
  let inverseOk = true;
  for (const path of inClass) {
    const probability = binaryPathProbability(path);
    classMass = addRational(classMass, probability);
    inverseOk = inverseOk && formatRational(probability) === formatRational(expected);
  }
  return {
    record: {
      days,
      required,
      paths: inClass.length,
      pathProbability: formatRational(expected),
    },
    inverseOk,
    sumOk: classMass.numerator === classMass.denominator,
  };
}

/** Exhaustively checks all 1,022 binary paths of one to nine days. */
export function binaryReflectionReport(): BinaryReflectionReport {
  const perDay: { days: number; paths: number }[] = [];
  const classes: BinaryPathClass[] = [];
  let totalPaths = 0;
  let inverseOk = true;
  let sumOk = true;
  for (let days = 1; days <= MAX_BINARY_PATH_DAYS; days += 1) {
    const paths = binaryPaths(days);
    perDay.push({ days, paths: paths.length });
    totalPaths += paths.length;
    for (let required = 0; required <= days; required += 1) {
      const check = checkPathClass(days, paths, required);
      classes.push(check.record);
      inverseOk = inverseOk && check.inverseOk;
      sumOk = sumOk && check.sumOk;
    }
  }
  return {
    totalPaths,
    perDay,
    classCount: classes.length,
    classes,
    allPathsInverseBinomial: inverseOk,
    allClassSumsOne: sumOk,
  };
}

/** How the uniform draw of each day is produced in the support check. */
export type DrawMode = "seeded" | "zero" | "max";

/** Result of closing one conditional reflection sequence. */
export interface ReflectionClosure {
  readonly mode: DrawMode;
  readonly days: number;
  readonly required: number;
  readonly totalReflections: number;
  readonly remaining: number;
  readonly supportGuardOk: boolean;
  readonly lastDecisionInSupport: boolean;
  readonly lastDecision: "success" | "failure";
  readonly forcedDecisions: number;
  readonly seed: string;
}

/** Deterministic uniform integer in [0, daysRemaining). */
function drawUniform(
  mode: DrawMode,
  state: bigint,
  daysRemaining: bigint,
): { readonly uniform: bigint; readonly state: bigint } {
  if (mode === "zero") return { uniform: 0n, state };
  if (mode === "max") return { uniform: daysRemaining - 1n, state };
  const next = nextDrawState(state);
  return { uniform: next % daysRemaining, state: next };
}

interface ClosureState {
  remaining: bigint;
  drawState: bigint;
  supportGuardOk: boolean;
  forcedDecisions: number;
  lastDecision: "success" | "failure";
  lastDecisionInSupport: boolean;
}

function assertReflectionTarget(days: number, required: number): void {
  if (
    !Number.isInteger(days) ||
    !Number.isInteger(required) ||
    days < 1 ||
    required < 0 ||
    required > days
  ) {
    throw new RangeError(`invalid reflection target: ${String(required)}/${String(days)}`);
  }
}

function reflectionStep(state: ClosureState, mode: DrawMode, daysRemaining: bigint): void {
  const forcedSuccess = state.remaining === daysRemaining;
  const forcedFailure = state.remaining === 0n;
  if (forcedSuccess || forcedFailure) state.forcedDecisions += 1;
  const draw = drawUniform(mode, state.drawState, daysRemaining);
  state.drawState = draw.state;
  const success = forcedSuccess || (!forcedFailure && draw.uniform < state.remaining);
  const probabilityNumerator = success ? state.remaining : daysRemaining - state.remaining;
  const decisionInSupport = probabilityNumerator > 0n;
  state.supportGuardOk = state.supportGuardOk && decisionInSupport;
  state.lastDecisionInSupport = decisionInSupport;
  if (success) {
    state.remaining -= 1n;
    state.lastDecision = "success";
  } else {
    state.lastDecision = "failure";
  }
}

/** Closes a sequence with exactly `required` successes without leaving the support. */
export function runReflectionClosure(
  days: number,
  required: number,
  mode: DrawMode,
): ReflectionClosure {
  assertReflectionTarget(days, required);
  const state: ClosureState = {
    remaining: BigInt(required),
    drawState: BigInt(REFLECTION_SEED),
    supportGuardOk: true,
    forcedDecisions: 0,
    lastDecision: "failure",
    lastDecisionInSupport: true,
  };
  for (let elapsed = 0; elapsed < days; elapsed += 1) {
    reflectionStep(state, mode, BigInt(days - elapsed));
  }
  return {
    mode,
    days,
    required,
    totalReflections: required - Number(state.remaining),
    remaining: Number(state.remaining),
    supportGuardOk: state.supportGuardOk,
    lastDecisionInSupport: state.lastDecisionInSupport,
    lastDecision: state.lastDecision,
    forcedDecisions: state.forcedDecisions,
    seed: mode === "seeded" ? REFLECTION_SEED : `deterministic-${mode}`,
  };
}

/** Target report for the 1,825 reflections in 3,650 days control. */
export interface ReflectionTargetReport {
  readonly days: number;
  readonly required: number;
  readonly binomialDigits: number;
  readonly binomial: string;
  readonly directRejection: Rational;
  readonly directRejectionDecimal: string;
  readonly modes: readonly ReflectionClosure[];
}

/** Computes the exact 3,650-day target and the three closure modes. */
export function reflectionTargetReport(): ReflectionTargetReport {
  const days = 3650;
  const required = 1825;
  const ways = binomial(days, required);
  const directRejection = rational(ways, 1n << BigInt(days));
  return {
    days,
    required,
    binomialDigits: ways.toString().length,
    binomial: ways.toString(),
    directRejection,
    directRejectionDecimal: formatDecimal(directRejection, 6),
    modes: [
      runReflectionClosure(days, required, "seeded"),
      runReflectionClosure(days, required, "zero"),
      runReflectionClosure(days, required, "max"),
    ],
  };
}

/** Applies r/n only when the remaining days are interchangeable. */
export function reflectionProbability(
  remaining: bigint,
  days: bigint,
  permutable: boolean,
): Attempt<Rational> {
  if (remaining < 0n || days <= 0n || remaining > days) {
    return contractError(
      "INVALID_REFLECTION_STATE",
      `estado de reflexão inválido: ${remaining.toString()}/${days.toString()}`,
    );
  }
  if (!permutable) {
    return contractError(
      "NON_PERMUTABLE_DAYS",
      "r/n exige dias permutáveis; a decisão de hoje altera a distribuição de amanhã",
    );
  }
  return { kind: "valid-candidate", published: true, candidate: rational(remaining, days) };
}
