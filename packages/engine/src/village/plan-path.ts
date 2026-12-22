/** Recognize short methods by their private prerequisite links, before any imagined response. */
import { MAX_DEPTH } from "./inference-profile.ts";
import type { Option, Recipe } from "./outcome-schema.ts";
import type { Abandonment, Method, Thought, Route, VillagePlanContext } from "./plan-schema.ts";

function validSource(input: Thought, row: Method) {
  if (row.owner !== input.resident || row.learnedAt > input.at) return false;
  if (row.gate?.path[0] === input.resident || row.tool === input.currency) return false;
  return row.price === 0 ? row.payee === null : row.payee !== null && row.payee !== input.account;
}

export function validRepertoire(input: Thought) {
  const { actions, tools } = input;
  return (
    actions.every((row) => validSource(input, row)) &&
    new Set(actions.map((row) => row.id)).size === actions.length &&
    new Set(tools).size === tools.length
  );
}

function link(first: Method, actions: Method[]) {
  const steps = [first];
  let current = first;
  while (current.grants !== null) {
    if (steps.length === MAX_DEPTH) return "DEPTH";
    const successors = actions.filter(
      (row) => row.goal === first.goal && row.requires === current.grants,
    );
    const [next] = successors;
    if (!next) return "MISSING_LINK";
    if (successors.length > 1) return "AMBIGUOUS";
    if (steps.includes(next)) return "CYCLE";
    steps.push(next);
    current = next;
  }
  return steps;
}

function affordable(input: Thought, steps: Method[], last: Abandonment | null) {
  let price = 0;
  for (const step of steps) {
    if (last && last.step === step.id && step.learnedAt <= last.at) return "PRIOR_FAILURE";
    if (step.tool !== null && !input.tools.includes(step.tool)) return "TOOL";
    price += step.price;
  }
  return price > input.cash ? "FUNDS" : null;
}

function terms(row: Option, action: Method) {
  return (
    action.requires === null &&
    row.goals.includes(action.goal) &&
    row.seconds === action.seconds &&
    row.money === action.price
  );
}

function assemble(context: VillagePlanContext, input: Thought, row: Option): Route | string {
  const { agenda, previous } = context;
  const { resident, at, account, currency, actions } = input;
  const first = actions.find((action) => action.id === row.id);
  if (!first) return "UNKNOWN";
  if (!terms(row, first)) return "TERMS";
  const steps = link(first, actions);
  if (typeof steps === "string") return steps;
  const issue = affordable(input, steps, previous?.lastAbandoned ?? null);
  if (issue) return issue;
  let deadline: number = agenda.until;
  for (const project of agenda.projects) {
    if (row.goals.includes(project.id)) deadline = Math.min(deadline, project.deadline);
  }
  return { resident, at, account, currency, deadline, goal: first.goal, steps };
}

function local(route: Route) {
  const [only] = route.steps;
  return route.steps.length === 1 && only?.gain === 0 && only.gate === null;
}

function recipe(id: number, route: Route): Recipe {
  const steps = route.steps.map(({ id, seconds, gain, gate }) => ({ id, seconds, gain, gate }));
  return { source: "TASK", id, steps };
}

/** Keep urgent reviews and waiting. Other non-task actions have their own admission rules. */
export function routes(context: VillagePlanContext, input: Thought) {
  const options: Option[] = [];
  const possible = new Map<number, Route>();
  const plans: Recipe[] = [];
  for (const row of context.agenda.options) {
    if (row.source === "WAIT" || row.source === "NEED") options.push(row);
    if (row.source !== "TASK") continue;
    const route = row.reason ?? assemble(context, input, row);
    if (typeof route === "string") {
      options.push({ ...row, score: null, weight: 0, reason: route });
      continue;
    }
    options.push(row);
    possible.set(row.id, route);
    if (!local(route)) plans.push(recipe(row.id, route));
  }
  return { possible, plans, agenda: { ...context.agenda, options } };
}
