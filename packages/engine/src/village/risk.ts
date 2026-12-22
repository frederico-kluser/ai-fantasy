/** Separate a personal expectation from willingness to bear the downside (MEN-04). */
import { err, ok, type Result } from "../domain/result.ts";
import { drawAddress, drawVillage } from "./draws.ts";
import { distribute, order } from "./risk-choice.ts";
import { trialHistory } from "./risk-evidence.ts";
import {
  lotterySchema,
  riskSchema,
  type Assessment,
  type Policy,
  type Row,
  type VillageActionProposal,
  type VillageRiskContext,
  type VillageRiskError,
  type VillageRiskPanel,
} from "./risk-schema.ts";
import { assess, actionKey, contributions, type Comparison } from "./risk-utility.ts";
export type {
  VillageRiskContext,
  VillageRiskError,
  VillageRiskPanel,
  VillageRiskRequest,
  VillageActionProposal,
  VillageProposalDraw,
} from "./risk-schema.ts";

type ComparisonResult = Result<VillageRiskPanel, VillageRiskError>;

function aligned({ outlook, values }: VillageRiskContext, { resident, at }: Policy) {
  return (
    outlook.resident === resident &&
    values.resident === resident &&
    outlook.at === at &&
    values.at === at &&
    outlook.until > at
  );
}

function evaluate(rows: Row[], context: Comparison) {
  const options: Assessment[] = [];
  const seen = new Set<string>();
  for (const row of rows) {
    const key = actionKey(row);
    if (seen.has(key) || (row.source === "WAIT" && row.id !== 0)) return null;
    seen.add(key);
    const assessment = assess(row, context);
    if (!assessment) return null;
    options.push(assessment);
  }
  return options;
}

// A refused or unexplored path cannot activate a hypothetical consequence.
function applicable(items: Policy["stakes"], rows: readonly Row[]) {
  const options = new Map(rows.map((row) => [actionKey(row), row]));
  return items.filter((item) => {
    const row = options.get(actionKey(item));
    if (!row) return true;
    if (row.reason !== null) return false;
    return row.stop === "BASELINE" || row.outcomes.length > 0 || item.reason === "BASELINE";
  });
}

function compare(context: VillageRiskContext, policy: Policy): ComparisonResult {
  if (!aligned(context, policy)) return err({ code: "INVALID_VIEW" });
  const { values, outlook } = context;
  const history = trialHistory(context);
  if (!history) return err({ code: "INVALID_VIEW" });
  const { stakes: items, ...settings } = policy;
  const stakes = contributions(values, applicable(items, outlook.options));
  if (!stakes) return err({ code: "INVALID_RISK" });
  const rows = [...outlook.options].sort(order);
  const options = evaluate(rows, { history, policy, stakes });
  if (!options) return err({ code: "INVALID_VIEW" });
  if (stakes.size) return err({ code: "INVALID_RISK" });
  const distribution = distribute(rows, options, policy);
  if (!distribution) return err({ code: "INVALID_VIEW" });
  const { at, until, resident } = outlook;
  return ok({
    ...settings,
    table: 1,
    at,
    until,
    resident,
    options,
    ...distribution,
  });
}

/** Compare every known option, including waiting and blocked options. No draws or mutations. */
export function assessVillageRisk(context: VillageRiskContext, raw: unknown): ComparisonResult {
  const parsed = riskSchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_RISK" });
  return compare(context, parsed.data);
}

/** Propose one first action with a single addressed receipt. Admission still belongs to the world. */
export function proposeVillageAction(
  context: VillageRiskContext,
  raw: unknown,
  draw: unknown,
): Result<VillageActionProposal, VillageRiskError> {
  const lottery = lotterySchema.safeParse(draw);
  if (!lottery.success) return err({ code: "INVALID_DRAW" });
  const comparison = assessVillageRisk(context, raw);
  if (!comparison.ok) return comparison;
  const panel = comparison.value;
  const { key, cause } = lottery.data;
  const address = drawAddress({
    domain: "DIRECT_CHOICE",
    purpose: 84,
    entity: panel.resident,
    instant: panel.at,
    cause,
    position: 0,
  });
  const weights = panel.groups.map((group) => group.weight);
  const result = drawVillage(key, address, { kind: "WEIGHTED", weights });
  if (!result.ok) return err({ code: "INVALID_DRAW" });
  const { outcome, receipt } = result.value;
  const selected = panel.groups[outcome]?.members[0];
  if (!selected) return err({ code: "INVALID_DRAW" });
  return ok({ panel, selected, receipt });
}
