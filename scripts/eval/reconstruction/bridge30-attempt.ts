/**
 * Budgeted witness search for the 30-day bridge. Only a complete routine is
 * published; an exhausted impossible domain yields a minimal core and a
 * budget cut yields an inconclusive outcome without any partial routine.
 */
import { bridgeChoiceWeight, isTravelDay, remainingHomeDays } from "./bridge30-core.ts";
import {
  BRIDGE30_MARGINS,
  bridgePathWeight,
  minimalBridgeCore,
  type BridgeDecision,
  type BridgeMargins,
  type BridgeVariant,
} from "./bridge30-core.ts";
import { contractError, type Attempt } from "./outcome.ts";

/** Complete thirty-day witness, always published as a whole interval. */
export interface BridgeCandidate {
  readonly routine: readonly BridgeDecision[];
  readonly careTotal: number;
  readonly workThroughDay20: number;
  readonly weightNumerator: bigint;
}

type SearchResult =
  | { readonly kind: "found"; readonly routine: readonly BridgeDecision[] }
  | { readonly kind: "exhausted"; readonly explored: number }
  | { readonly kind: "budget"; readonly explored: number };

interface SearchState {
  readonly variant: BridgeVariant;
  readonly margins: BridgeMargins;
  readonly budget: number;
  readonly visited: Set<string>;
  readonly routine: BridgeDecision[];
  explored: number;
  exceeded: boolean;
}

function bridgeStateFeasible(day: number, care: number, margins: BridgeMargins): boolean {
  if (care > margins.careTotal) return false;
  if (care + remainingHomeDays(day) < margins.careTotal) return false;
  if (day <= 20 && care > 17 - margins.minWorkThroughDay20) return false;
  if (day === 21 && care > 17 - margins.minWorkThroughDay20) return false;
  return true;
}

function explore(state: SearchState, day: number, care: number, caredYesterday: boolean): boolean {
  if (day > 30) return care === state.margins.careTotal;
  if (!enterState(state, day, care, caredYesterday)) return false;
  return isTravelDay(day)
    ? exploreTravel(state, day, care)
    : exploreHome(state, day, care, caredYesterday);
}

function enterState(
  state: SearchState,
  day: number,
  care: number,
  caredYesterday: boolean,
): boolean {
  if (!bridgeStateFeasible(day, care, state.margins)) return false;
  const key = `${String(day)}|${String(care)}|${caredYesterday ? "1" : "0"}`;
  if (state.visited.has(key)) return false;
  if (state.explored >= state.budget) {
    state.exceeded = true;
    return false;
  }
  state.explored += 1;
  state.visited.add(key);
  return true;
}

function exploreTravel(state: SearchState, day: number, care: number): boolean {
  state.routine.push("travel");
  if (explore(state, day + 1, care, false)) return true;
  state.routine.pop();
  return false;
}

function exploreChoice(
  state: SearchState,
  day: number,
  care: number,
  caredYesterday: boolean,
  decision: "care" | "work",
): boolean {
  const weight = bridgeChoiceWeight(state.variant, day, caredYesterday, decision);
  if (weight === 0) return false;
  state.routine.push(decision);
  const nextCare = care + (decision === "care" ? 1 : 0);
  if (explore(state, day + 1, nextCare, decision === "care")) return true;
  state.routine.pop();
  return false;
}

function exploreHome(
  state: SearchState,
  day: number,
  care: number,
  caredYesterday: boolean,
): boolean {
  if (exploreChoice(state, day, care, caredYesterday, "care")) return true;
  return exploreChoice(state, day, care, caredYesterday, "work");
}

function validMargins(margins: BridgeMargins): boolean {
  const inRange = (value: number): boolean => Number.isInteger(value) && value >= 0 && value <= 30;
  return inRange(margins.careTotal) && inRange(margins.minWorkThroughDay20);
}

function validRequest(variant: string, margins: BridgeMargins, budget: number): boolean {
  const variants: readonly string[] = ["no-retraction", "retraction", "uniform"];
  return (
    variants.includes(variant) && validMargins(margins) && Number.isInteger(budget) && budget >= 0
  );
}

function searchBridge(
  variant: BridgeVariant,
  margins: BridgeMargins,
  budget: number,
): SearchResult {
  const state: SearchState = {
    variant,
    margins,
    budget,
    visited: new Set(),
    routine: [],
    explored: 0,
    exceeded: false,
  };
  const found = explore(state, 1, 0, false);
  if (found) return { kind: "found", routine: [...state.routine] };
  return state.exceeded
    ? { kind: "budget", explored: state.explored }
    : { kind: "exhausted", explored: state.explored };
}

function countDecision(
  routine: readonly BridgeDecision[],
  decision: BridgeDecision,
  untilDay: number,
): number {
  let total = 0;
  for (let day = 1; day <= untilDay; day += 1) {
    if (routine[day - 1] === decision) total += 1;
  }
  return total;
}

/** Attempts the bridge with a budget over states and an optional margin set. */
export function attemptBridge30(
  variant: BridgeVariant,
  margins: BridgeMargins = BRIDGE30_MARGINS,
  budget: number,
): Attempt<BridgeCandidate> {
  if (!validRequest(variant, margins, budget)) {
    return contractError("INVALID_MARGINS", "variante, margens ou orçamento inválidos");
  }
  const search = searchBridge(variant, margins, budget);
  if (search.kind === "budget") {
    return { kind: "inconclusive", published: false, explored: search.explored, budget };
  }
  if (search.kind === "exhausted") {
    return {
      kind: "proved-impossible",
      published: false,
      core: minimalBridgeCore(margins),
    };
  }
  return {
    kind: "valid-candidate",
    published: true,
    candidate: {
      routine: search.routine,
      careTotal: countDecision(search.routine, "care", 30),
      workThroughDay20: countDecision(search.routine, "work", 20),
      weightNumerator: bridgePathWeight(variant, search.routine),
    },
  };
}
