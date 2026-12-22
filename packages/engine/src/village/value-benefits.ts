/** Score the already projected consequences of one feasible option before any choice. */
import { pressureOf } from "../character/maslow.ts";
import { BP_SCALE, clampInt, mulBp } from "../domain/math.ts";
import { err, ok } from "../domain/result.ts";
import {
  benefitSchema,
  type Benefit,
  type BenefitLine,
  type BenefitScore,
  type Policy,
  type Valuation,
} from "./value-schema.ts";

function compare(a: Benefit, b: Benefit): number {
  if (a.beneficiary !== b.beneficiary) return a.beneficiary - b.beneficiary;
  if (a.dimension !== b.dimension) return a.dimension < b.dimension ? -1 : 1;
  return a.cause - b.cause;
}

interface Pool {
  readonly first: Benefit;
  readonly effects: Map<number, number>;
}

function collect(rows: Benefit[]): Valuation<{ pools: Pool[]; duplicates: number }> {
  const pools: Pool[] = [];
  let duplicates = 0;
  for (const row of rows.sort(compare)) {
    const last = pools.at(-1);
    if (last?.first.beneficiary !== row.beneficiary || last.first.dimension !== row.dimension) {
      pools.push({ first: row, effects: new Map([[row.cause, row.after]]) });
      continue;
    }
    if (last.first.before !== row.before || last.first.weight !== row.weight)
      return err({ code: "BENEFIT_CONFLICT" });
    const previous = last.effects.get(row.cause);
    if (previous !== undefined && previous !== row.after) return err({ code: "BENEFIT_CONFLICT" });
    if (previous !== undefined) duplicates += 1;
    last.effects.set(row.cause, row.after);
  }
  return ok({ pools, duplicates });
}

function retention(policy: Policy, dimension: Benefit["dimension"]) {
  if (["FOOD", "WATER", "REST", "SHELTER"].includes(dimension)) return BP_SCALE;
  return BP_SCALE - mulBp(BP_SCALE - policy.floor, pressureOf(policy.lowerDeficit));
}

function scoreLine(policy: Policy, pool: Pool): BenefitLine {
  const { beneficiary, dimension, before, weight } = pool.first;
  const relief = [...pool.effects.values()].reduce((sum, x) => sum + before - x, 0);
  const after = clampInt(before - relief, 0, BP_SCALE);
  const utility = (d: number) => (policy.curve === "LINEAR" ? d : mulBp(d, d));
  const raw = utility(before) - utility(after);
  const retained = retention(policy, dimension);
  const points = mulBp(mulBp(weight, retained), raw);
  return {
    beneficiary,
    dimension,
    before,
    after,
    weight,
    causes: [...pool.effects.keys()],
    raw,
    retained,
    points,
  };
}

/** Each benefit is counted once per beneficiary, dimension, horizon and cause.
 * Exposes the unsuppressed relief, retention factor and costs for comparisons.
 * This is a private diagnostic. It never predicts the outcome or draws an action.
 */
export function scoreVillageBenefits(raw: unknown): Valuation<BenefitScore> {
  const parsed = benefitSchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_BENEFIT" });
  const policy = parsed.data;
  if (!policy.available) return err({ code: "UNAVAILABLE" });
  const grouped = collect(policy.benefits);
  if (!grouped.ok) return grouped;
  const { duplicates, pools } = grouped.value;
  const lines = pools.map((pool) => scoreLine(policy, pool));
  const { from, until, cost, promise } = policy;
  const promiseCost = promise?.broken === true ? promise.cost : 0;
  const total = lines.reduce((sum, row) => sum + row.points, 0) - cost - promiseCost;
  return ok({
    from,
    until,
    lines,
    duplicates,
    cost,
    promiseCause: promise?.cause ?? null,
    promiseCost,
    total,
  });
}
