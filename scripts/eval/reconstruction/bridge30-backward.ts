/**
 * Reverse recurrence of the 30-day bridge: h(day, care, yesterday) is the mass
 * of valid continuations, computed by memoized recursion independent of the
 * forward propagation.
 */
import {
  BRIDGE30_DAYS,
  BRIDGE30_MARGINS,
  bridgeWeights,
  isTravelDay,
  remainingHomeDays,
  type BridgeMargins,
  type BridgeMassResult,
  type BridgeVariant,
} from "./bridge30-core.ts";

interface MassCell {
  readonly weight: bigint;
  readonly count: bigint;
  readonly day16Weight: bigint;
  readonly day16Count: bigint;
}

const ZERO: MassCell = { weight: 0n, count: 0n, day16Weight: 0n, day16Count: 0n };

interface SearchContext {
  readonly variant: BridgeVariant;
  readonly margins: BridgeMargins;
  readonly memo: Map<string, MassCell>;
  visitedStates: number;
}

function combine(left: MassCell, right: MassCell): MassCell {
  return {
    weight: left.weight + right.weight,
    count: left.count + right.count,
    day16Weight: left.day16Weight + right.day16Weight,
    day16Count: left.day16Count + right.day16Count,
  };
}

function scaled(cell: MassCell, weight: number): MassCell {
  const factor = BigInt(weight);
  return {
    weight: cell.weight * factor,
    count: cell.count,
    day16Weight: cell.day16Weight * factor,
    day16Count: cell.day16Count,
  };
}

function validState(day: number, care: number, margins: BridgeMargins): boolean {
  if (care > margins.careTotal) return false;
  if (care + remainingHomeDays(day) < margins.careTotal) return false;
  if (day <= 20 && care > 17 - margins.minWorkThroughDay20) return false;
  if (day === 21 && care > 17 - margins.minWorkThroughDay20) return false;
  return true;
}

function combineHomeChoice(
  child: MassCell,
  choiceWeight: number,
  day: number,
  careChoice: boolean,
): MassCell {
  const factor = BigInt(choiceWeight);
  if (day === 16) {
    return careChoice
      ? {
          weight: factor * child.weight,
          count: child.count,
          day16Weight: factor * child.weight,
          day16Count: child.count,
        }
      : { weight: factor * child.weight, count: child.count, day16Weight: 0n, day16Count: 0n };
  }
  return {
    weight: factor * child.weight,
    count: child.count,
    day16Weight: factor * child.day16Weight,
    day16Count: child.day16Count,
  };
}

function solveHome(
  context: SearchContext,
  day: number,
  care: number,
  caredYesterday: boolean,
): MassCell {
  const weights = bridgeWeights(context.variant, day, caredYesterday);
  const careChild = solve(context, day + 1, care + 1, true);
  const workChild = solve(context, day + 1, care, false);
  return combine(
    combineHomeChoice(careChild, weights.care, day, true),
    combineHomeChoice(workChild, weights.work, day, false),
  );
}

function solve(
  context: SearchContext,
  day: number,
  care: number,
  caredYesterday: boolean,
): MassCell {
  if (day > BRIDGE30_DAYS) {
    return care === context.margins.careTotal
      ? { weight: 1n, count: 1n, day16Weight: 0n, day16Count: 0n }
      : ZERO;
  }
  if (!validState(day, care, context.margins)) return ZERO;
  const key = `${String(day)}|${String(care)}|${caredYesterday ? "1" : "0"}`;
  const cached = context.memo.get(key);
  if (cached !== undefined) return cached;
  context.visitedStates += 1;
  const result = isTravelDay(day)
    ? scaled(solve(context, day + 1, care, false), 4)
    : solveHome(context, day, care, caredYesterday);
  context.memo.set(key, result);
  return result;
}

/** Independent reverse recurrence of the exact bridge masses. */
export function backwardBridge30(
  variant: BridgeVariant,
  margins: BridgeMargins = BRIDGE30_MARGINS,
): BridgeMassResult {
  const context: SearchContext = {
    variant,
    margins,
    memo: new Map(),
    visitedStates: 0,
  };
  const root = solve(context, 1, 0, false);
  return {
    acceptedNumerator: root.weight,
    acceptedCount: root.count,
    day16CareNumerator: root.day16Weight,
    day16CareCount: root.day16Count,
    visitedStates: context.visitedStates,
  };
}
