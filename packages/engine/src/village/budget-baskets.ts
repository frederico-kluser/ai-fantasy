/** Exact small-basket comparison with shared cash, personal authority and stock limits. */
import { itemAt } from "../domain/lookup.ts";
import { benefitsOf } from "./budget-benefits.ts";
import { jointVisits } from "./budget-leisure.ts";
import type {
  BudgetAlternative,
  BudgetBenefit,
  BudgetPreference,
  BudgetRefusal,
  Candidate,
  Plan,
  VillageBudgetContext,
} from "./budget-schema.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";
import { freeBalanceOf } from "./ledger-query.ts";
import type { VillageVisits } from "./visits-types.ts";

interface Basket extends BudgetAlternative {
  readonly rows: Candidate[];
  readonly benefits: BudgetBenefit[];
  readonly visits: VillageVisits | null;
}
interface Preference {
  readonly points: number;
  readonly basket: Basket;
}
export interface Comparison {
  selected: Basket;
  readonly alternatives: Map<VillageFactId, Basket>;
  readonly personal: Map<ResidentId, Preference>;
  readonly feasible: Set<VillageFactId>;
}

function fits(ctx: VillageBudgetContext, plan: Plan, rows: Candidate[], available: number) {
  const caps = new Map(plan.authorizations.map((row) => [row.resident, row.limit]));
  const units = new Map<string, number>();
  let cash = available;
  for (const row of rows) {
    const cap = caps.get(row.proposer);
    if (cap === undefined || cap < row.price) return false;
    caps.set(row.proposer, cap - row.price);
    cash -= row.price;
    if (cash < 0) return false;
    if (row.resource === null || row.vendor === null) continue;
    const key = [row.vendor, row.resource].join("/");
    const stock = units.get(key) ?? freeBalanceOf(ctx.ledger, row.vendor, row.resource);
    if (stock < row.quantity) return false;
    units.set(key, stock - row.quantity);
  }
  return true;
}

function basket(rows: Candidate[], visits: VillageVisits | null): Basket {
  const benefits = benefitsOf(rows);
  const score = benefits.reduce((n, row) => n + row.points, 0);
  const food = benefits.reduce((n, row) => n + (row.kind === "MEAL" ? row.points : 0), 0);
  const cost = rows.reduce((n, row) => n + row.price, 0);
  return { rows, benefits, visits, score, food, cost, events: rows.map((row) => row.eventId) };
}

/** Prefer food, then total utility, lower expense, then lexicographically earlier event ids. */
function stronger(a: Basket, b: Basket): boolean {
  if (a.food !== b.food) return a.food > b.food;
  if (a.score !== b.score) return a.score > b.score;
  if (a.cost !== b.cost) return a.cost < b.cost;
  for (let i = 0; i < Math.min(a.events.length, b.events.length); i++) {
    const difference = itemAt(a.events, i) - itemAt(b.events, i);
    if (difference !== 0) return difference < 0;
  }
  return a.events.length < b.events.length;
}

function preferences(winners: Comparison, current: Basket) {
  const pointsByResident = new Map<ResidentId, number>();
  for (const row of current.benefits) {
    const prior = pointsByResident.get(row.resident) ?? 0;
    pointsByResident.set(row.resident, prior + row.points);
  }
  const recipients = [...pointsByResident].sort(([a], [b]) => a - b);
  for (const [resident, points] of recipients) {
    const old = winners.personal.get(resident);
    if (old && old.points > points) continue;
    if (old?.points === points && old.basket.cost <= current.cost) continue;
    winners.personal.set(resident, { points, basket: current });
  }
}

function include(winners: Comparison, candidates: Candidate[], current: Basket) {
  if (stronger(current, winners.selected)) winners.selected = current;
  preferences(winners, current);
  for (const row of candidates) {
    if (current.events.includes(row.eventId)) {
      winners.feasible.add(row.eventId);
      continue;
    }
    const other = winners.alternatives.get(row.eventId);
    if (!other || stronger(current, other)) winners.alternatives.set(row.eventId, current);
  }
}

/** Empty basket is always feasible. At most twelve dated proposals enter one comparison. */
export function compareBaskets(
  ctx: VillageBudgetContext,
  plan: Plan,
  candidates: Candidate[],
  available: number,
): Comparison {
  const empty = basket([], ctx.visits ?? null);
  const winners: Comparison = {
    selected: empty,
    personal: new Map(),
    feasible: new Set(),
    alternatives: new Map(candidates.map((row) => [row.eventId, empty])),
  };
  const count = 1 << candidates.length;
  for (let mask = 1; mask < count; mask++) {
    const rows = candidates.filter((_, i) => (mask & (1 << i)) !== 0);
    if (!fits(ctx, plan, rows, available)) continue;
    const outings = rows.flatMap(({ leisure }) => (leisure ? [leisure] : []));
    const visits = jointVisits(ctx, outings);
    if (outings.length > 0 && !visits) continue;
    include(winners, candidates, basket(rows, visits));
  }
  return winners;
}

export function alternativeOf(winners: Comparison, event: VillageFactId): BudgetAlternative {
  const row = winners.alternatives.get(event);
  if (!row) return { cost: 0, food: 0, score: 0, events: [] };
  return { cost: row.cost, food: row.food, score: row.score, events: row.events };
}

export function priorities(winners: Comparison): BudgetPreference[] {
  return [...winners.personal.entries()]
    .sort(([a], [b]) => a - b)
    .map(([resident, row]) => ({ resident, points: row.points, events: row.basket.events }));
}

export function declined(
  winners: Comparison,
  candidates: Candidate[],
  plan: Plan,
  available: number,
) {
  const refused: BudgetRefusal[] = [];
  for (const row of candidates) {
    const { eventId, price } = row;
    if (winners.selected.events.includes(eventId)) continue;
    const cap = plan.authorizations.find((entry) => entry.resident === row.proposer);
    if (!cap || price > cap.limit) refused.push({ eventId, reason: "LIMIT" });
    else if (price > available) refused.push({ eventId, reason: "NO_CASH" });
    else if (!winners.feasible.has(eventId)) refused.push({ eventId, reason: "NO_STOCK" });
    else refused.push({ eventId, reason: "OUTRANKED" });
  }
  return refused;
}
