/** One acquisition and one set of independently attributable benefits. */
import { div } from "../domain/math.ts";
import { itemAt } from "../domain/lookup.ts";
import type { BudgetBenefit, BudgetHousing, Candidate, Portion } from "./budget-schema.ts";
import type { ResidentId } from "./ids.ts";

interface Share {
  readonly resident: ResidentId;
  readonly units: number;
}

/** Whole currency units, largest fractional remainder first, then lowest beneficiary id. */
function split(price: number, portions: readonly Share[]) {
  const total = portions.reduce((sum, row) => sum + row.units, 0);
  const pieces = portions.map(({ resident, units }) => {
    const product = price * units;
    return { resident, units, cost: div(product, total), rest: product % total };
  });
  let remaining = price - pieces.reduce((sum, piece) => sum + piece.cost, 0);
  pieces.sort((a, b) => b.rest - a.rest || a.resident - b.resident);
  for (const row of pieces) {
    if (remaining === 0) break;
    row.cost++;
    remaining--;
  }
  return pieces.sort((a, b) => a.resident - b.resident);
}

export function shelterBenefits(home: BudgetHousing): BudgetBenefit[] {
  const portions = home.occupants.map((resident) => ({ resident, units: 1 }));
  return split(home.paid, portions).map(({ resident, units, cost }) => ({
    kind: "HOUSING",
    resident,
    units,
    cost,
    points: 0,
    eventId: null,
    operationId: home.operationId,
  }));
}

function utility(row: Portion, units: number) {
  return div(row.importance * units, row.halfSat + units);
}

function marginal(tracker: Map<string, number>, offer: Candidate, part: Portion) {
  const key = [offer.kind, offer.resource, part.resident].join("/");
  const prior = tracker.get(key) ?? 0;
  tracker.set(key, prior + part.units);
  return utility(part, prior + part.units) - utility(part, prior);
}

/** Call once in canonical event order per basket so an extra serving earns only its margin. */
export function benefitsOf(offers: readonly Candidate[]): BudgetBenefit[] {
  const history = new Map<string, number>();
  const benefits: BudgetBenefit[] = [];
  for (const offer of offers) {
    const { eventId, kind, operationId } = offer;
    if (offer.leisure?.chosen) {
      const points = offer.leisure.chosen.benefit.total;
      benefits.push({
        eventId,
        kind,
        operationId,
        resident: offer.proposer,
        units: 1,
        cost: offer.price,
        points,
      });
      continue;
    }
    const costs = split(offer.price, offer.portions);
    for (const [i, part] of offer.portions.entries()) {
      const { resident, units } = part;
      const cost = itemAt(costs, i).cost;
      const points = marginal(history, offer, part);
      benefits.push({ eventId, kind, operationId, resident, units, cost, points });
    }
  }
  return benefits;
}
