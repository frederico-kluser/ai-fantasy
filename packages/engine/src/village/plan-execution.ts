/** Real admission and interruption of accepted plans, separate from personal projections. */
import { err, ok, type Result } from "../domain/result.ts";
import { hashState } from "../session/hash.ts";
import type { VillageLedger } from "./ledger.ts";
import { inspect, reserve, settle } from "./plan-ledger.ts";
import {
  booking,
  command,
  type Attempt,
  type Reason,
  type Request,
  type VillagePlanDecision,
  type VillagePlanBooking,
  type VillagePlanError,
  type VillagePlanState,
  type VillagePlanUpdate,
  type VillagePlanWorld,
} from "./plan-schema.ts";

type Route = VillagePlanState["route"];
type Step = Route["steps"][number];
type Update = Result<VillagePlanUpdate, VillagePlanError>;
interface Cause {
  reason: Reason;
  step: Step;
  observed: number | null;
}

function abandoned(state: VillagePlanState, cause: Cause, at: number): VillagePlanState {
  const { goal, steps } = state.route;
  const { reason, observed, step } = cause;
  const root = steps[0]?.id ?? step.id;
  const lastAbandoned = {
    root,
    goal,
    step: step.id,
    cause: step.cause,
    at,
    paid: state.paid,
    reason,
    observed,
  };
  return { ...state, at, status: "ABANDONED", holds: [], lastAbandoned };
}

function compatible(route: Route, input: VillagePlanBooking, ledger: VillageLedger) {
  return input.at === route.at && input.resident === route.resident && input.at >= ledger.instant;
}

/**
 * Accept a decision sealed by the coordinator, never the raw action map.
 * Reserve the required units together or retain a personal resource failure.
 */
export function reserveVillagePlan(
  ledger: VillageLedger,
  decision: VillagePlanDecision,
  raw: unknown,
): Update {
  const parsed = booking.safeParse(raw);
  const { route, lastAbandoned } = decision;
  const first = route?.steps[0];
  if (!parsed.success || !route || !first) return err({ code: "INVALID_PLAN" });
  const { at, expected, operation } = parsed.data;
  if (!compatible(route, parsed.data, ledger) || expected !== hashState(decision))
    return err({ code: "STALE_PLAN" });
  const opened = reserve(ledger, route, operation);
  if (!opened) return err({ code: "INVALID_WORLD" });
  const state: VillagePlanState = {
    formatVersion: 1,
    route,
    at,
    status: "ACTIVE",
    paid: 0,
    completed: [],
    holds: [],
    lastAbandoned,
  };
  if (opened === "RESOURCE") {
    const cause: Cause = { reason: opened, observed: null, step: first };
    return ok({ ledger, state: abandoned(state, cause, at) });
  }
  return ok({ ledger: opened.ledger, state: { ...state, holds: opened.holds } });
}

function fits(state: VillagePlanState, input: Request) {
  const { route, completed } = state;
  const start = completed.length + Number(input.kind === "ATTEMPT");
  const left = route.steps.slice(start).reduce((sum, row) => sum + row.seconds, 0);
  return input.at + left <= route.deadline;
}

function termsMatch(step: Step, attempt: Attempt, ledger: VillageLedger) {
  if (step.payee !== null && !ledger.accounts.some((row) => row.account === step.payee))
    return false;
  return attempt.price === step.price && attempt.payee === step.payee && attempt.tool === step.tool;
}

function refusal({ state, ledger }: VillagePlanWorld, step: Step, attempt: Attempt): Reason | null {
  if (attempt.access !== "OPEN") return attempt.access;
  if (!attempt.qualified) return "PREREQUISITE";
  if (!termsMatch(step, attempt, ledger)) return "TERMS";
  const { at, from, freeUntil } = attempt;
  const previous = state.completed.at(-1)?.at ?? state.route.at;
  if (from < previous || at - from !== step.seconds || at > freeUntil) return "TIME";
  return null;
}

function authorized(world: VillagePlanWorld, at: number, proposition: number) {
  const { resident } = world.state.route;
  const result = world.claims.read({ resident, proposition, at });
  if (!result.ok) return null;
  const view = result.value;
  if (view.cut !== at || view.resident !== resident || view.proposition !== proposition)
    return null;
  if (view.alternatives.some((row) => row.evidence.some((cue) => cue.receivedAt > at))) return null;
  return view;
}

function changed(world: VillagePlanWorld, at: number, step: Step) {
  const { gate } = step;
  if (!gate) return null;
  const { at: created } = world.state.route;
  const { proposition, version } = gate;
  const view = authorized(world, at, proposition);
  if (!view) return false;
  const observed = view.acceptedVersion;
  if (observed === null || observed === version) return null;
  const winner = view.alternatives.find((row) => row.version === observed);
  if (!winner) return false;
  return winner.evidence.some((cue) => cue.receivedAt > created) ? observed : null;
}

function reconsider(world: VillagePlanWorld, at: number): Cause | false | null {
  const { state } = world;
  for (const step of state.route.steps.slice(state.completed.length)) {
    const observed = changed(world, at, step);
    if (observed === false) return false;
    if (observed !== null) return { reason: "NEWS", step, observed };
  }
  return null;
}

function block(
  world: VillagePlanWorld,
  input: Request,
  step: Step,
  missing: boolean,
): Cause | false | null {
  const { state } = world;
  const stop = (reason: Reason) => ({ reason, step, observed: null });
  if (missing) return stop("RESOURCE");
  if (input.kind === "QUIT") return stop("QUIT");
  if (!fits(state, input)) return stop("TIME");
  const review = reconsider(world, input.at);
  if (review !== null || input.kind !== "ATTEMPT") return review;
  const reason = refusal(world, step, input);
  return reason ? stop(reason) : null;
}

function confirm(world: VillagePlanWorld, input: Attempt, step: Step): Update {
  const { ledger, state } = world;
  const { route, holds, completed } = state;
  const end = completed.length + 1 === route.steps.length;
  const { at, from, operation } = input;
  const paid = settle(ledger, route, { at, operation, holds, end }, step);
  if (!paid) return err({ code: "INVALID_WORLD" });
  const receipt = { at, from, step: step.id, price: step.price, operation: paid.payment };
  return ok({
    ledger: paid.ledger,
    state: {
      ...state,
      at,
      status: end ? "COMPLETED" : "ACTIVE",
      holds: paid.remaining,
      paid: state.paid + step.price,
      completed: [...completed, receipt],
    },
  });
}

function nextStep(state: VillagePlanState, input: Request) {
  const step = state.route.steps[state.completed.length];
  if (!step || (input.kind === "ATTEMPT" && input.step !== step.id)) return null;
  return step;
}

function current({ state, ledger }: VillagePlanWorld, input: Request) {
  return (
    state.status === "ACTIVE" &&
    input.resident === state.route.resident &&
    input.at >= state.at &&
    input.at >= ledger.instant &&
    input.expected === hashState(state)
  );
}

/**
 * Recheck the next step against an authoritative world receipt, handle a voluntary stop
 * or review a newly delivered claim. Reject out-of-order or inconsistent coordinator data.
 * A failed real attempt publishes the explanation and releases the remaining holds together.
 */
export function advanceVillagePlan(world: VillagePlanWorld, raw: unknown): Update {
  const parsed = command.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_PLAN" });
  const input = parsed.data;
  if (!current(world, input)) return err({ code: "STALE_PLAN" });
  const { state, ledger } = world;
  const step = nextStep(state, input);
  if (!step) return err({ code: "STALE_PLAN" });
  const actual = inspect(ledger, state);
  if (!actual) return err({ code: "INVALID_WORLD" });
  const cause = block(world, input, step, actual.missing);
  if (cause === false) return err({ code: "INVALID_VIEW" });
  const { at, operation } = input;
  if (cause) {
    const update = settle(
      ledger,
      state.route,
      { at, operation, holds: actual.holds, end: true },
      null,
    );
    if (!update) return err({ code: "INVALID_WORLD" });
    return ok({ state: abandoned(state, cause, at), ledger: update.ledger });
  }
  if (input.kind === "ATTEMPT") return confirm(world, input, step);
  return ok({ state: { ...state, at }, ledger });
}
