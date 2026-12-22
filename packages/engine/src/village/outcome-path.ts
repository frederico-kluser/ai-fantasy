/** Evaluate only a short known sequence. Every refusal terminates its own branch. */
import { BP_SCALE, div, mulBp } from "../domain/math.ts";
import { ok, err, type Result } from "../domain/result.ts";
import type { InferenceBudget } from "./inference-budget.ts";
import { anticipate, type Reader } from "./outcome-evidence.ts";
import type { Expectation, Failure, Outcome, Projection, Recipe, Step } from "./outcome-schema.ts";

export interface Search {
  budget: InferenceBudget;
  depth: number;
  read: Reader;
  at: number;
}

interface Path {
  seen: Set<string>;
  outcomes: Outcome[];
  expectations: Expectation[];
  time: number;
  value: number;
  mass: number;
}

function repeated(state: Path, { id, gate }: Step) {
  const key = String(id);
  if (state.seen.has(key)) return true;
  state.seen.add(key);
  if (!gate) return false;
  const question = String(gate.proposition) + ":" + gate.path.join(".");
  if (state.seen.has(question)) return true;
  state.seen.add(question);
  return false;
}

function branch(state: Path, step: Step, expectation: Expectation, loss: number) {
  const success = mulBp(state.mass, expectation.probability);
  const probability = state.mass - success;
  if (probability > 0) {
    state.outcomes.push({
      probability,
      value: state.value + loss,
      step: step.id,
      reason: "REFUSED",
    });
  }
  state.expectations.push(expectation);
  state.mass = success;
}

/** Charge each response separately, even when a previous one would exhaust the budget. */
function imagine(search: Search, state: Path, step: Step): Failure | null {
  const { budget, read } = search;
  if (repeated(state, step)) return "CYCLE";
  if (!step.gate) {
    if (!budget.take("responses")) return "BUDGET";
  } else {
    const prediction = anticipate(read, step.gate, step.id);
    if (!prediction.ok) return prediction.error;
    if (!budget.take("responses") || !budget.take("responses")) return "BUDGET";
    branch(state, step, prediction.value, step.gate.loss);
  }
  state.value += step.gain;
  return null;
}

function project(state: Path, last: number): Projection {
  const { mass, value, expectations, outcomes } = state;
  if (mass > 0) outcomes.push({ step: last, reason: "SUCCESS", probability: mass, value });
  const total = outcomes.reduce((sum, row) => sum + row.value * row.probability, 0);
  return {
    stop: mass > 0 ? "COMPLETE" : "RISK",
    expected: div(total, BP_SCALE),
    expectations,
    outcomes,
  };
}

function advance(search: Search, state: Path, step: Step, deadline: number): Failure | null {
  if (!search.budget.take("plans")) return "BUDGET";
  state.time += step.seconds;
  return state.time > deadline ? "TIME" : imagine(search, state, step);
}

/** Incomplete projections return no conditional value or partial responses. */
export function explore(
  search: Search,
  plan: Recipe,
  score: number,
  deadline: number,
): Result<Projection, Failure> {
  const state: Path = {
    seen: new Set(),
    outcomes: [],
    expectations: [],
    time: search.at,
    value: score,
    mass: BP_SCALE,
  };
  let last = 0;
  for (const [index, step] of plan.steps.entries()) {
    if (index >= search.depth) return err("DEPTH");
    const failure = advance(search, state, step, deadline);
    if (failure) return err(failure);
    last = step.id;
    if (!state.mass) break;
  }
  return ok(project(state, last));
}
