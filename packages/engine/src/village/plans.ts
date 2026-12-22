/** Compose an executable recommendation without consulting a workshop or advancing time. */
import { err, ok, type Result } from "../domain/result.ts";
import type { VillageOutlook } from "./outcomes.ts";
import { projectVillageOutcomes } from "./outcomes.ts";
import { routes, validRepertoire } from "./plan-path.ts";
import {
  planning,
  type Rank,
  type Thought,
  type VillagePlanContext,
  type VillagePlanDecision,
  type VillagePlanError,
} from "./plan-schema.ts";
import { assessVillageRisk, type VillageRiskPanel } from "./risk.ts";
import { actionKey } from "./risk-utility.ts";

export type {
  VillagePlanRequest,
  VillagePlanContext,
  VillagePlanDecision,
  VillagePlanState,
  VillagePlanError,
  VillagePlanWorld,
  VillagePlanCommand,
  VillagePlanBooking,
  VillagePlanUpdate,
} from "./plan-schema.ts";
export { reserveVillagePlan, advanceVillagePlan } from "./plan-execution.ts";

type Assessment = Result<VillagePlanDecision, VillagePlanError>;
type Paths = ReturnType<typeof routes>;

function latest({ previous }: VillagePlanContext, input: Thought) {
  if (!previous) return true;
  return (
    previous.route.resident === input.resident &&
    previous.at <= input.at &&
    previous.status !== "ACTIVE"
  );
}

function compare(input: Thought, context: VillagePlanContext, outlook: VillageOutlook) {
  const { formatVersion, resident, at, intelligence, selfConfidence, risk } = input;
  const { values, archive } = context;
  const exhausted = outlook.trace.some((row) => row.stop === "BUDGET");
  const options = outlook.options.map((row) => {
    if (row.reason || row.stop === "BASELINE") return row;
    if (row.stop === "COMPLETE" && !exhausted) return row;
    const reason = row.stop === "COMPLETE" ? "BUDGET" : row.stop;
    return { ...row, score: null, expected: null, weight: 0, reason };
  });
  const policy = { formatVersion, resident, at, intelligence, selfConfidence, ...risk };
  return assessVillageRisk({ outlook: { ...outlook, options }, values, archive }, policy);
}

function ranks(outlook: VillageOutlook, panel: VillageRiskPanel) {
  const entries = new Map(panel.options.map((row) => [actionKey(row), row]));
  const choices: Rank[] = [];
  const local: Rank[] = [];
  for (const row of outlook.options) {
    const value = entries.get(actionKey(row))?.utility;
    if (typeof value !== "number") continue;
    const { source, id } = row;
    const target = row.stop === "BASELINE" ? local : choices;
    target.push({ source, id, value });
  }
  // An equal score retains the first item in the personal agenda, with local actions first.
  const baseline = local.sort((a, b) => b.value - a.value)[0];
  if (!baseline) return null;
  const selected = choices.reduce((best, row) => (row.value > best.value ? row : best), baseline);
  return { baseline, selected };
}

function audit(outlook: VillageOutlook) {
  return outlook.trace.map((row) => {
    const projected = row.stop === "COMPLETE" || row.stop === "RISK";
    const entry = outlook.options.find((candidate) => actionKey(candidate) === actionKey(row));
    const expected = projected ? (entry?.expected ?? null) : null;
    return { ...row, expected };
  });
}

function decision(
  context: VillagePlanContext,
  input: Thought,
  paths: Paths,
  outlook: VillageOutlook,
): Assessment {
  const panel = compare(input, context, outlook);
  if (!panel.ok) return err({ code: "INVALID_VIEW" });
  const result = ranks(outlook, panel.value);
  if (!result) return err({ code: "INVALID_VIEW" });
  const { selected } = result;
  const route = selected.source === "TASK" ? (paths.possible.get(selected.id) ?? null) : null;
  const { resident, at, cost } = outlook;
  const { options } = panel.value;
  const excluded = options.flatMap(({ source, id, reason }) =>
    source === "TASK" && reason ? [{ id, reason }] : [],
  );
  const evidence =
    outlook.options.find((row) => actionKey(row) === actionKey(selected))?.expectations ?? [];
  return ok({
    formatVersion: 1,
    resident,
    at,
    ...result,
    route,
    cost,
    trace: audit(outlook),
    evidence,
    options,
    excluded,
    lastAbandoned: context.previous?.lastAbandoned ?? null,
  });
}

/**
 * Compare known steps and the best local option in one bounded private search.
 * The context contains authenticated engine projections. The versioned request records
 * the resident's repertoire, resources as perceived and risk policy. No draw or hold occurs.
 */
export function composeVillagePlan(context: VillagePlanContext, raw: unknown): Assessment {
  const parsed = planning.safeParse(raw);
  if (!parsed.success || !validRepertoire(parsed.data)) return err({ code: "INVALID_PLAN" });
  const input = parsed.data;
  if (!latest(context, input)) return err({ code: "INVALID_VIEW" });
  const paths = routes(context, input);
  const { formation, claims } = context;
  const {
    formatVersion,
    resident,
    at,
    importance,
    stress,
    intelligence,
    perceptiveness,
    selfConfidence,
    limit,
  } = input;
  const forecast = projectVillageOutcomes(
    { agenda: paths.agenda, formation, claims },
    {
      formatVersion,
      resident,
      at,
      importance,
      stress,
      intelligence,
      perceptiveness,
      selfConfidence,
      limit,
      detail: true,
      plans: paths.plans,
    },
  );
  if (!forecast.ok) return err({ code: "INVALID_VIEW" });
  return decision(context, input, paths, forecast.value);
}
