/** Integer logit table v1 and deterministic effect grouping. */
import { itemAt } from "../domain/lookup.ts";
import { BP_SCALE, div, mulBp } from "../domain/math.ts";
import { MAX_DRAW_BOUND } from "../rng/uniform.ts";
import { canonicalize } from "../session/canonical.ts";
import type { Action, Assessment, Group, Policy, Row } from "./risk-schema.ts";

const LIMIT = 32;
const TEMPERATURES = [1, 2, 4, 8, 16];
const STEP = 16;
// exp(−1/16) to six decimal places. The recurrence keeps three extra digits.
function buildTable() {
  const weights: number[] = [];
  let units = 1_000_000_000;
  for (let index = 0; index <= STEP * 16; index += 1) {
    weights.push(Math.max(1, div(units + 500, 1000)));
    units = div(units * 939413 + 500000, 1000000);
  }
  return weights;
}
const TABLE = buildTable();

function weight(gap: number, temperature: number) {
  const index = div(gap * STEP, temperature);
  return TABLE[index] ?? 1;
}

interface Bucket {
  key: string;
  utility: number;
  rows: Assessment[];
}

function effect(row: Row, outcomes: Assessment["outcomes"]) {
  const { source, goals, need, seconds, money } = row;
  const id = source === "TASK" ? null : row.id;
  const gates = row.expectations.map(({ proposition, version }) => ({
    proposition,
    version,
  }));
  return canonicalize({
    source,
    id,
    goals: [...goals].sort((a, b) => a - b),
    need,
    seconds,
    money,
    gates,
    outcomes: outcomes.map(({ reason, probability, base, stakes }) => ({
      reason,
      probability,
      base,
      stakes,
    })),
  });
}

export function order(first: Action, second: Action) {
  if (first.source === second.source) return first.id - second.id;
  return first.source < second.source ? -1 : 1;
}

function bucketsOf(rows: Row[], options: Assessment[]) {
  const buckets = new Map<string, Bucket>();
  for (const [index, option] of options.entries()) {
    const { utility, outcomes } = option;
    if (utility === null) continue;
    const key = effect(itemAt(rows, index), outcomes);
    const bucket = buckets.get(key) ?? { key, utility, rows: [] };
    bucket.rows.push(option);
    buckets.set(key, bucket);
  }
  return [...buckets.values()].sort((a, b) => (a.key < b.key ? -1 : 1));
}

function group(bucket: Bucket, index: number): Group {
  const members = bucket.rows.map(({ source, id }) => ({ source, id }));
  for (const row of bucket.rows) row.group = index;
  return { members, utility: bucket.utility, baseWeight: 0, weight: 0 };
}

function transfer(groups: Group[], paralysis: number) {
  const wait = groups.find((row) => row.members[0]?.source === "WAIT");
  if (!wait) return false;
  for (const row of groups) {
    if (row === wait) continue;
    const share = mulBp(row.weight, paralysis);
    row.weight -= share;
    wait.weight += share;
  }
  return true;
}

/** All admitted groups could tie. Keep even that mass inside one TEM-02 draw. */
export function fallbackUnit(count: number) {
  return Math.min(BP_SCALE, div(MAX_DRAW_BOUND, count));
}

/** Price a complete list of effects. Callers own these mutable copies of the groups. */
export function weighEffects(
  groups: Group[],
  { impulsivity, paralysis }: Pick<Policy, "impulsivity" | "paralysis">,
) {
  const temperature = itemAt(TEMPERATURES, Math.min(4, div(impulsivity * 5, BP_SCALE)));
  const overflow = Math.max(0, groups.length - LIMIT);
  if (groups.length > MAX_DRAW_BOUND) return null;
  const scale = overflow ? fallbackUnit(groups.length) : 0;
  const peak = groups.reduce((top, row) => Math.max(top, row.utility), Number.MIN_SAFE_INTEGER);
  for (const group of groups) {
    const gap = peak - group.utility;
    group.baseWeight = overflow ? Number(gap === 0) * scale : weight(gap, temperature);
    group.weight = group.baseWeight;
  }
  if (!transfer(groups, paralysis)) return null;
  const best = groups.find((row) => row.utility === peak)?.members[0];
  if (!best) return null;
  return { temperature, overflow, groups, best };
}

/** Give each effect one ticket. Keep its aliases visible but out of the draw. */
export function distribute(rows: Row[], options: Assessment[], policy: Policy) {
  const buckets = bucketsOf(rows, options);
  const result = weighEffects(buckets.map(group), policy);
  if (!result) return null;
  for (const [index, bucket] of buckets.entries())
    itemAt(bucket.rows, 0).weight = itemAt(result.groups, index).weight;
  return result;
}
