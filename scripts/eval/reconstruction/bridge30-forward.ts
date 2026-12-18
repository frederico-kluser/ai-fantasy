/**
 * Forward propagation of the 30-day bridge, keeping exact integer weights over
 * 4^30 and the indicator that day 16 was a care day.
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

interface ForwardCell {
  readonly weight: bigint;
  readonly count: bigint;
  readonly day16Weight: bigint;
  readonly day16Count: bigint;
}

type ForwardMap = Map<string, ForwardCell>;

const ZERO: ForwardCell = { weight: 0n, count: 0n, day16Weight: 0n, day16Count: 0n };

function stateKey(care: number, caredYesterday: boolean): string {
  return `${String(care)}|${caredYesterday ? "1" : "0"}`;
}

function addCell(target: ForwardMap, key: string, contribution: ForwardCell): void {
  const current = target.get(key) ?? ZERO;
  target.set(key, {
    weight: current.weight + contribution.weight,
    count: current.count + contribution.count,
    day16Weight: current.day16Weight + contribution.day16Weight,
    day16Count: current.day16Count + contribution.day16Count,
  });
}

function contributedCell(cell: ForwardCell, choiceWeight: number): ForwardCell {
  return {
    weight: cell.weight * BigInt(choiceWeight),
    count: cell.count,
    day16Weight: cell.day16Weight * BigInt(choiceWeight),
    day16Count: cell.day16Count,
  };
}

function day16Cell(
  cell: ForwardCell,
  day: number,
  care: boolean,
  choiceWeight: number,
): ForwardCell {
  if (day === 16) {
    return care
      ? {
          weight: cell.weight * BigInt(choiceWeight),
          count: cell.count,
          day16Weight: cell.weight * BigInt(choiceWeight),
          day16Count: cell.count,
        }
      : contributedCell(cell, choiceWeight);
  }
  return contributedCell(cell, choiceWeight);
}

function keptState(care: number, day: number, margins: BridgeMargins): boolean {
  if (care > margins.careTotal) return false;
  if (care + remainingHomeDays(day + 1) < margins.careTotal) return false;
  if (day <= 20 && care > 17 - margins.minWorkThroughDay20) return false;
  return true;
}

function advanceHomeDay(
  next: ForwardMap,
  cell: ForwardCell,
  context: {
    readonly day: number;
    readonly care: number;
    readonly caredYesterday: boolean;
    readonly variant: BridgeVariant;
  },
): void {
  const weights = bridgeWeights(context.variant, context.day, context.caredYesterday);
  const careCount = context.care + 1;
  if (weights.care > 0) {
    addCell(next, stateKey(careCount, true), day16Cell(cell, context.day, true, weights.care));
  }
  if (weights.work > 0) {
    addCell(next, stateKey(context.care, false), day16Cell(cell, context.day, false, weights.work));
  }
}

function nextLayer(
  states: ForwardMap,
  day: number,
  variant: BridgeVariant,
  margins: BridgeMargins,
): ForwardMap {
  const next: ForwardMap = new Map();
  for (const [key, cell] of states) {
    const [careText = "0", yesterdayText = "0"] = key.split("|");
    const care = Number(careText);
    const caredYesterday = yesterdayText === "1";
    if (isTravelDay(day)) {
      addCell(next, stateKey(care, false), contributedCell(cell, 4));
      continue;
    }
    advanceHomeDay(next, cell, { day, care, caredYesterday, variant });
  }
  for (const key of [...next.keys()]) {
    const care = Number(key.split("|")[0] ?? "0");
    if (!keptState(care, day, margins)) next.delete(key);
  }
  return next;
}

/** Independent forward propagation of the exact bridge masses. */
export function forwardBridge30(
  variant: BridgeVariant,
  margins: BridgeMargins = BRIDGE30_MARGINS,
): BridgeMassResult {
  let states: ForwardMap = new Map([[stateKey(0, false), { ...ZERO, weight: 1n, count: 1n }]]);
  let visitedStates = 1;
  for (let day = 1; day <= BRIDGE30_DAYS; day += 1) {
    states = nextLayer(states, day, variant, margins);
    visitedStates += states.size;
  }
  let acceptedNumerator = 0n;
  let acceptedCount = 0n;
  let day16CareNumerator = 0n;
  let day16CareCount = 0n;
  for (const [key, cell] of states) {
    const care = Number(key.split("|")[0] ?? "0");
    if (care !== margins.careTotal) continue;
    acceptedNumerator += cell.weight;
    acceptedCount += cell.count;
    day16CareNumerator += cell.day16Weight;
    day16CareCount += cell.day16Count;
  }
  return { acceptedNumerator, acceptedCount, day16CareNumerator, day16CareCount, visitedStates };
}
