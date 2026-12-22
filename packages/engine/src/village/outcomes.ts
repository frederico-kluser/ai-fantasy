/** Isolated forecasts over observed evidence and a private agenda (MEN-03, ADR 0075). */
import { div } from "../domain/math.ts";
import { ok, err, type Result } from "../domain/result.ts";
import { InferenceBudget } from "./inference-budget.ts";
import { privateReader, surprises } from "./outcome-evidence.ts";
import { explore, type Search } from "./outcome-path.ts";
import {
  outcomeSchema,
  type Alternative,
  type Limits,
  type Option,
  type Recipe,
  type Request,
  type Projection,
  type Trace,
  type VillageOutcomeContext,
  type VillageOutlook,
  type VillageOutcomeError,
} from "./outcome-schema.ts";
export type {
  VillageOutcomeContext,
  VillageOutcomeRequest,
  VillageOutcomeError,
  VillageOutlook,
} from "./outcome-schema.ts";

type Agenda = VillageOutcomeContext["agenda"];
type Candidate = { plan: Recipe; score: number; index: number; deadline: number };
type OutcomeResult = Result<VillageOutlook, VillageOutcomeError>;

function bounds({ importance, intelligence, stress, limit }: Request): Limits {
  const capacity = Math.max(0, Math.min(importance, intelligence) - stress);
  const depth = 1 + Number(capacity >= 3500) + Number(capacity >= 7000);
  const width = 2 + div(capacity * 4, 10000);
  return { depth, width, limit: Math.min(limit, 4 + div(capacity * 60, 10000)) };
}

function aligned({ agenda, formation, prior }: VillageOutcomeContext, { resident, at }: Request) {
  if (agenda.resident !== resident || formation.resident !== resident) return false;
  if (agenda.at !== at || formation.at !== at) return false;
  return !prior || (prior.resident === resident && prior.at < at);
}

function deadline(agenda: Agenda, row: Option) {
  const goals = new Set(row.goals);
  let end: number = agenda.until;
  for (const goal of agenda.projects) if (goals.has(goal.id)) end = Math.min(end, goal.deadline);
  return end;
}

function candidates(agenda: Agenda, input: Request) {
  const seen = new Set<number>();
  const known: Candidate[] = [];
  for (const plan of input.plans) {
    const index = agenda.options.findIndex(
      (row) => row.id === plan.id && row.source === plan.source,
    );
    const row = agenda.options[index];
    if (!row || seen.has(index) || row.seconds !== plan.steps[0]?.seconds) return null;
    if (plan.steps.some((step) => step.gate?.path[0] === input.resident)) return null;
    seen.add(index);
    if (row.score !== null)
      known.push({ plan, index, score: row.score, deadline: deadline(agenda, row) });
  }
  return known.sort((a, b) => b.score - a.score || a.deadline - b.deadline || a.index - b.index);
}

function local(option: Option): Alternative {
  const stop = option.score === null ? "INELIGIBLE" : "BASELINE";
  return { ...option, stop, expected: option.score, expectations: [], outcomes: [] };
}

function select(options: Alternative[]) {
  let best = null;
  for (const { source, id, expected } of options) {
    if (expected === null) continue;
    if (!best || expected > best.value) best = { source, id, value: expected };
  }
  return best;
}

function estimate(search: Search, entry: Candidate, admitted: boolean): Projection | null {
  const { score, plan, deadline } = entry;
  const fallback = { expected: score, expectations: [], outcomes: [] };
  if (!admitted) return { ...fallback, stop: "WIDTH" };
  const attempt = explore(search, plan, score, deadline);
  if (attempt.ok) return attempt.value;
  if (attempt.error === "INVALID_VIEW") return null;
  search.budget.discard();
  return { ...fallback, stop: attempt.error };
}

function forecast(search: Search, options: Alternative[], known: Candidate[], limits: Limits) {
  const trace: Trace[] = [];
  for (const [rank, entry] of known.entries()) {
    const { plan, index, deadline } = entry;
    const before = search.budget.used;
    const analysis = estimate(search, entry, rank < limits.width - 1);
    const row = options[index];
    if (!analysis || !row) return null;
    options[index] = { ...row, ...analysis };
    const spent = search.budget.used - before;
    trace.push({ source: plan.source, id: plan.id, deadline, spent, stop: analysis.stop });
  }
  return trace;
}

function compare(
  context: VillageOutcomeContext,
  input: Request,
  known: Candidate[],
): OutcomeResult {
  const limits = bounds(input);
  const budget = new InferenceBudget(limits.limit);
  const read = privateReader(context, input, budget);
  const options = context.agenda.options.map(local);
  const baseline = select(options);
  const { at, resident } = input;
  const trace = forecast({ at, read, depth: limits.depth, budget }, options, known, limits);
  const best = select(options);
  const errors = surprises(read, context.prior);
  if (!baseline || !best || !trace || !errors) return err({ code: "INVALID_VIEW" });
  return ok({
    formatVersion: 1,
    profile: 1,
    resident,
    at,
    until: context.agenda.until,
    baseline,
    best,
    options,
    limits,
    cost: budget.snapshot(),
    errors,
    trace: input.detail ? trace : [],
  });
}

/**
 * Compare short, privately known sequences under one joint action, response and belief budget.
 * Preserve every immediate option. A new private receipt can contradict a previous forecast.
 * This operation neither draws nor reserves any world resource.
 */
export function projectVillageOutcomes(
  context: VillageOutcomeContext,
  raw: unknown,
): OutcomeResult {
  const decoded = outcomeSchema.safeParse(raw);
  if (!decoded.success) return err({ code: "INVALID_OUTCOMES" });
  const input = decoded.data;
  if (!aligned(context, input)) return err({ code: "INVALID_VIEW" });
  const known = candidates(context.agenda, input);
  if (!known) return err({ code: "INVALID_OUTCOMES" });
  return compare(context, input, known);
}
