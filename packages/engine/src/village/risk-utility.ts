/** Value one resident's branch balances, preserving each distinct stake exactly once. */
import { BP_SCALE, div, mulBp } from "../domain/math.ts";
import { perceived, type History } from "./risk-evidence.ts";
import type {
  Action,
  Assessment,
  Balance,
  Branch,
  Policy,
  Row,
  Stake,
  WeightedStake,
} from "./risk-schema.ts";
import { valueOfTarget, type VillageValues } from "./values.ts";

type Matrix = Map<string, Map<string, WeightedStake>>;
export interface Comparison {
  policy: Policy;
  history: History;
  stakes: Matrix;
}

export function actionKey({ source, id }: Action) {
  return source + ":" + String(id);
}
function branchKey(row: Action, { step, reason }: Pick<Branch, "step" | "reason">) {
  return actionKey(row) + ":" + String(step) + ":" + reason;
}
function compare(a: Stake["target"], b: Stake["target"]) {
  if (a.kind === b.kind) return a.id - b.id;
  return a.kind < b.kind ? -1 : 1;
}

/** A stake is an additional, previously unpriced impact. The recipient is not an oracle. */
export function contributions(values: VillageValues, stakes: Stake[]): Matrix | null {
  const result: Matrix = new Map();
  for (const row of stakes) {
    const { target, change } = row;
    const personal = valueOfTarget(values, target);
    if (!personal || (target.kind === "PERSON" && target.id === values.resident)) return null;
    const weight = Math.max(personal.attachment, personal.duty, personal.utility);
    const key = branchKey(row, row);
    const balances = result.get(key) ?? new Map<string, WeightedStake>();
    const recipient = target.kind + String(target.id);
    const prior = balances.get(recipient);
    if (prior && prior.change !== change) return null;
    balances.set(recipient, { target, change, weight, points: mulBp(weight, change) });
    result.set(key, balances);
  }
  return result;
}

function account(row: Row, event: Branch, ledger: Matrix): Balance {
  const key = branchKey(row, event);
  const stakes = Array.from(ledger.get(key)?.values() ?? []).sort((a, b) =>
    compare(a.target, b.target),
  );
  ledger.delete(key);
  const base = event.value;
  return { ...event, base, stakes, value: stakes.reduce((sum, item) => sum + item.points, base) };
}

function average(outcomes: Balance[], scale: (points: number) => number) {
  return div(
    outcomes.reduce((sum, item) => sum + item.probability * scale(item.value), 0),
    BP_SCALE,
  );
}

function adjust(
  outcomes: Balance[],
  { variant, courage }: Policy,
  expected: number,
  downside: number,
) {
  if (variant.kind === "TOLERANCE") return mulBp(downside, mulBp(variant.rho, BP_SCALE - courage));
  if (variant.kind === "ASYMMETRIC") {
    const weighted = average(outcomes, (amount) =>
      amount < 0 ? mulBp(amount, variant.lambda) : amount,
    );
    return expected - weighted;
  }
  return 0;
}

function bounded(value: number) {
  return Number.isSafeInteger(value) && Math.abs(value) <= 4294967295;
}

function valid({ probability, value }: Branch) {
  return (
    Number.isSafeInteger(probability) &&
    probability > 0 &&
    probability <= BP_SCALE &&
    bounded(value)
  );
}

function validProjection(row: Row, score: number) {
  const events = row.outcomes;
  if (!bounded(score) || events.length > 4 || !events.every(valid)) return false;
  if (!events.length) return row.expected === score;
  const sum = events.reduce((total, event) => total + event.probability, 0);
  const total = events.reduce((value, event) => value + event.value * event.probability, 0);
  return sum === BP_SCALE && row.expected === div(total, BP_SCALE);
}

function refused({ source, id, reason }: Row): Assessment {
  return {
    source,
    id,
    reason,
    estimate: null,
    outcomes: [],
    expected: null,
    downside: null,
    penalty: null,
    pressureCost: 0,
    utility: null,
    group: null,
    weight: 0,
  };
}

/** Fail closed on bad units or mass before any replacement by experience. */
export function assess(row: Row, comparison: Comparison): Assessment | null {
  const { policy, history, stakes } = comparison;
  if (row.reason !== null) return row.score === null && row.expected === null ? refused(row) : null;
  if (row.score === null || !validProjection(row, row.score)) return null;
  const { estimate, events } = perceived(row, policy, history);
  const outcomes = events.map((event) => account(row, event, stakes));
  const expected = average(outcomes, (points) => points);
  const downside = average(outcomes, (points) => Math.max(0, -points));
  const penalty = adjust(outcomes, policy, expected, downside);
  const pressureCost = row.source === "WAIT" ? mulBp(10, policy.pressure) : 0;
  const utility = expected - penalty - pressureCost;
  return {
    ...refused(row),
    estimate,
    outcomes,
    expected,
    downside,
    penalty,
    pressureCost,
    utility,
  };
}
