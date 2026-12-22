/** Personal material preferences and achievable conditions (PSI-06, ADR 0068). */
import { err, ok } from "../domain/result.ts";
import type { DeepReadonly } from "../presets/primitives.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import { audited, budgetOf, obstacle, type Budget } from "./material-budget.ts";
import { conclusion, materialHistory, originalHome } from "./material-history.ts";
import { effectsOf, needsOf, type Needs } from "./material-motives.ts";
import {
  materialSchema,
  type MaterialResult,
  type Memory,
  type Target,
  type VillageMaterialContext,
} from "./material-schema.ts";
import { TRANSACTION_INT_MAX } from "./transaction-types.ts";
import { villageValuesAt, type VillageValues } from "./values.ts";

export type {
  VillageMaterialContext,
  VillageMaterialError,
  VillageMaterialRequest,
} from "./material-schema.ts";

interface Outlook {
  readonly history: Memory;
  readonly needs: Needs;
  readonly budget: Budget;
  readonly values: VillageValues;
}

function resolution(outlook: Outlook, target: Target, priority: number) {
  const end = conclusion(target, outlook.history);
  if (end) {
    const state = end.reason === null ? ("SATISFIED" as const) : ("ABANDONED" as const);
    return { state, reason: null, reviewAt: null, priority: 0, end };
  }
  const reason = obstacle(outlook.budget, target, priority);
  const state = reason === null ? ("OPEN" as const) : ("DEFERRED" as const);
  return { state, reason, reviewAt: outlook.budget.until, priority, end: null };
}

function assess(outlook: Outlook, target: Target) {
  const { history, values, needs } = outlook;
  const { kind, alias, at, cost, features } = target;
  const home = originalHome(history.signals, target);
  const origin = { alias, at, home: home?.alias ?? null, features: features?.alias ?? null };
  const { effects, object } = effectsOf(target, history, values, needs);
  const priority =
    effects.SHELTER +
    effects.PRIVACY +
    effects.STABILITY +
    effects.AUTONOMY +
    effects.PRESTIGE +
    effects.ATTACHMENT +
    effects.UTILITY;
  return {
    id: alias,
    kind,
    target: target.target,
    origin,
    cost,
    features,
    object,
    effects,
    ...resolution(outlook, target, priority),
  };
}

function project(history: Memory, values: VillageValues, budget: Budget) {
  const { resident, at } = values;
  const { current, reference, fear } = history;
  const needs = needsOf(values, history);
  const outlook = { history, values, needs, budget };
  const goals = history.targets.map((target) => assess(outlook, target));
  const wait = {
    kind: "WAIT" as const,
    priority: 0,
    cost: { money: 0, seconds: 0, currency: budget.currency },
  };
  return {
    formatVersion: 1 as const,
    profile: 1 as const,
    resident,
    at,
    current,
    reference,
    fear,
    needs,
    budget,
    goals,
    wait,
  };
}

/** Private options in receipt order, including deferred, completed and abandoned goals. */
export type VillageMaterialGoals = DeepReadonly<ReturnType<typeof project>>;

function aligned(context: VillageMaterialContext, resident: number, at: Instant) {
  const { routine } = context;
  return (
    resident === routine.resident &&
    Number.isSafeInteger(at) &&
    at === (routine.day + 1) * SECONDS_PER_DAY &&
    at + SECONDS_PER_DAY <= TRANSACTION_INT_MAX
  );
}

/**
 * Reconstruct one resident's goals from a v1 request at the end of a closed LAR-06 day.
 * Reject inconsistent private evidence, identities or budgets without changing any source.
 * Currency, time and hypothetical relief remain separate. No choice is made here.
 */
export function villageMaterialGoalsAt(
  context: VillageMaterialContext,
  raw: unknown,
  at: Instant,
): MaterialResult<VillageMaterialGoals> {
  const decoded = materialSchema.safeParse(raw);
  if (!decoded.success) return err({ code: "INVALID_MATERIAL_INPUT" });
  const request = decoded.data;
  if (!aligned(context, request.resident, at) || !audited(context))
    return err({ code: "INVALID_BUDGET" });
  const values = villageValuesAt(context, request.values, at);
  if (!values.ok) return err({ code: "INVALID_EVIDENCE" });
  const history = materialHistory(context, request, at);
  if (!history) return err({ code: "INVALID_EVIDENCE" });
  const budget = budgetOf(context.routine, history, at);
  return ok(project(history, values.value, budget));
}
