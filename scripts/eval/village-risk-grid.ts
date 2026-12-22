/** Compare the public integer choice rule with a forty-decimal exponential outside the engine. */
import { assessVillageRisk, choiceWeights } from "@ai-fantasy/engine";
import { must } from "./village-encounter-fixtures.ts";
import { grid, POLICY } from "./village-risk-fixtures.ts";

const UNIT = 10n ** 40n;
const SCALE = 1_000_000;

// Positive Taylor series up to x = 17, followed by inversion. Convert only final ratios.
function decay(gap: number, temperature: number) {
  let term = UNIT;
  let sum = UNIT;
  for (let index = 1; index <= 180; index++) {
    term = (term * BigInt(gap)) / BigInt(index * temperature);
    sum += term;
  }
  return (UNIT * UNIT) / sum;
}

function divergence(weights: number[], reference: bigint[]) {
  const total = weights.reduce((sum, count) => sum + count, 0);
  const exact = reference.reduce((sum, value) => sum + value, 0n);
  const difference = weights.map((weight, index) => {
    const target = reference[index] ?? 0n;
    const gap = BigInt(weight) * exact - target * BigInt(total);
    return Math.abs(Number(gap) / Number(BigInt(total) * exact));
  });
  return Math.max(...difference);
}

function row(build: ReturnType<typeof grid>, index: number, temperature: number, gap: number) {
  const scene = build([3, 3 - gap]);
  const result = must(assessVillageRisk(scene, { ...POLICY, impulsivity: index * 2000 }));
  const options = result.options;
  const target = options[1];
  if (result.temperature !== temperature || target?.utility !== 3 - gap)
    throw new Error("Invalid risk grid");
  const reference = decay(gap, temperature);
  const absolute = divergence(
    options.map((option) => option.weight),
    [UNIT, reference, decay(3, temperature)],
  );
  const raw = Math.abs(
    Number(BigInt(target.weight) * UNIT - reference * BigInt(SCALE)) / Number(UNIT * BigInt(SCALE)),
  );
  return { absolute, raw };
}

function probabilities(weights: number[]) {
  const total = weights.reduce((sum, x) => sum + x, 0);
  return weights.map((weight) => weight / total);
}

function concentration(weights: number[]) {
  const shares = probabilities(weights);
  const entropy = shares.reduce((sum, p) => (p > 0 ? sum - p * Math.log(p) : sum), 0);
  const removed = weights.map((_, index) => {
    const cut = weights.map((mass, j) => (j === index ? 0 : mass));
    if (cut.every((weight) => weight === 0)) return null;
    return Math.max(...probabilities(cut).map((p, j) => Math.abs(p - (shares[j] ?? 0))));
  });
  return { peak: Math.max(...shares), entropy, sixth: shares[5] ?? 0, removed };
}

function six() {
  const utilities = [5, 4, 3, 2, 1];
  const context = grid(5)(utilities);
  const result = must(assessVillageRisk(context, POLICY));
  const maximum = concentration([1, 0, 0, 0, 0, 0]);
  const topFive = concentration([...choiceWeights(utilities, 0), 0]);
  const logit = concentration(result.options.map((option) => option.weight));
  const hot = must(assessVillageRisk(context, { ...POLICY, impulsivity: 10000 }));
  const diffuse = concentration(hot.options.map((option) => option.weight));
  const sixth = { maximum: maximum.sixth, topFive: topFive.sixth, logit: logit.sixth };
  return { sixth, maximum, topFive, logit, diffuse };
}

/** All integer gaps through sixteen temperatures, the first tail element and a global bound. */
export function checkRiskTable() {
  const build = grid(2);
  const temperatures = [1, 2, 4, 8, 16];
  let maximumError = 0;
  let maxWeightError = 0;
  let cases = 0;
  for (const [index, temperature] of temperatures.entries()) {
    for (let gap = 0; gap <= 16 * temperature + 1; gap++) {
      const { absolute, raw } = row(build, index, temperature, gap);
      maximumError = Math.max(maximumError, absolute);
      maxWeightError = Math.max(maxWeightError, raw);
      cases += 1;
    }
  }
  const bound = 33 * Math.max(1 / SCALE, maxWeightError + 1e-12);
  return { temperatures, cases, maximumError, maxWeightError, bound, ...six() };
}
