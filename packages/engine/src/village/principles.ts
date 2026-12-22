/** Evaluate one loyalty dilemma and isolate its consequences from the first-action proposal. */
import { canonicalize } from "../session/canonical.ts";
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { villageConscienceAt } from "./principle-history.ts";
import {
  conductSchema,
  type Conflict,
  type Plan,
  type VillageConductProposal,
  type VillageConscience,
  type VillagePrincipleContext,
  type VillagePrincipleError,
  type VillagePrinciplePanel,
} from "./principle-schema.ts";
import { assessVillageRisk } from "./risk.ts";
import { weighEffects } from "./risk-choice.ts";
import { drawConduct } from "./risk-lottery.ts";
import { lotterySchema, type Stake, type VillageRiskPanel } from "./risk-schema.ts";

export { villageConscienceAt } from "./principle-history.ts";
export type {
  VillagePrinciple,
  VillagePrincipleRequest,
  VillagePrincipleContext,
  VillagePrinciplePanel,
  VillagePrincipleError,
  VillageConductProposal,
  VillageConscienceContext,
  VillageConscience,
} from "./principle-schema.ts";

type Option = VillageRiskPanel["options"][number];
type Decision = Result<VillagePrinciplePanel, VillagePrincipleError>;

function task(panel: VillageRiskPanel, id: number) {
  return panel.options.find((row) => row.source === "TASK" && row.id === id);
}

/** Attach the known loss to each possible end of keeping the promise or waiting. */
function exposed(
  panel: VillageRiskPanel,
  keep: Option,
  threat: NonNullable<VillageConscience["threat"]>,
) {
  const stakes: Stake[] = [];
  for (const { source, id, group, outcomes } of panel.options) {
    if (group === null || (group !== keep.group && source !== "WAIT")) continue;
    for (const { step, reason } of outcomes) {
      stakes.push({
        source,
        id,
        step,
        reason,
        target: { kind: "PERSON", id: threat.dependent },
        change: -threat.loss,
      });
    }
  }
  return stakes;
}
function outlook(
  context: VillagePrincipleContext,
  { risk, keep }: Plan,
  { threat }: VillageConscience,
) {
  const baseline = assessVillageRisk(context, risk);
  if (!baseline.ok || !threat) return baseline;
  const faithful = task(baseline.value, keep);
  if (!faithful) return baseline;
  const costs = exposed(baseline.value, faithful, threat);
  return assessVillageRisk(context, { ...risk, stakes: [...risk.stakes, ...costs] });
}

function verdict(difference: number | null): Conflict["verdict"] {
  if (difference === null) return "BLOCKED";
  if (difference === 0) return "TIED";
  return difference < 0 ? "RESIST" : "PREFER_VIOLATION";
}

function compare(panel: VillageRiskPanel, plan: Plan, resistance: number): Conflict | null {
  const { keep, violate } = plan;
  const first = task(panel, keep);
  const second = task(panel, violate);
  if (!first || !second || (first.group !== null && first.group === second.group)) return null;
  const advantage =
    first.utility === null || second.utility === null ? null : second.utility - first.utility;
  const difference = advantage === null ? null : advantage - resistance;
  return {
    keep,
    violate,
    group: second.group,
    advantage,
    resistance,
    difference,
    verdict: verdict(difference),
  };
}

function adjusted(panel: VillageRiskPanel, conflict: Conflict): VillageRiskPanel | null {
  if (conflict.group === null || !conflict.resistance) return panel;
  const groups = panel.groups.map((row, index) => ({
    ...row,
    members: [...row.members],
    utility: row.utility - (index === conflict.group ? conflict.resistance : 0),
  }));
  const distribution = weighEffects(groups, panel);
  if (!distribution) return null;
  const options = panel.options.map((option) => {
    if (option.group === null) return option;
    const group = itemAt(groups, option.group);
    const leader = group.members[0];
    const weight = leader?.source === option.source && leader.id === option.id ? group.weight : 0;
    return { ...option, utility: group.utility, weight };
  });
  return { ...panel, ...distribution, options };
}

/** Compare a promise and a violation on the same feasible set. No proposal, appraisal or draw is committed. */
export function assessVillagePrinciple(context: VillagePrincipleContext, raw: unknown): Decision {
  const input = conductSchema.safeParse(raw);
  if (!input.success) return err({ code: "INVALID_PRINCIPLE" });
  const plan = input.data;
  const state = villageConscienceAt(context, plan.principle, context.outlook.at);
  if (!state.ok) return state;
  const conscience = state.value;
  const original = outlook(context, plan, conscience);
  if (!original.ok) return original;
  const conflict = compare(original.value, plan, conscience.conviction);
  if (!conflict) return err({ code: "INVALID_PRINCIPLE" });
  const panel = adjusted(original.value, conflict);
  if (!panel) return err({ code: "INVALID_VIEW" });
  return ok({ conscience, conflict, panel });
}

/** A later cut may never give a previously used cause a different meaning. */
function consistent(
  proposals: VillagePrincipleContext["proposals"],
  current: VillageConductProposal,
) {
  const { panel, receipt, conscience } = current;
  for (const prior of proposals ?? []) {
    if (prior.panel.at > panel.at || prior.panel.resident !== panel.resident) continue;
    if (prior.receipt.address.cause !== receipt.address.cause) continue;
    const sameAddress = prior.panel.at === panel.at;
    const sameWord =
      prior.conscience.id === conscience.id && prior.conscience.since === conscience.since;
    if ((sameAddress || sameWord) && canonicalize(prior) !== canonicalize(current)) return false;
  }
  return true;
}

/** Draw once, only after considering resistance. An executed breach requires a separate personal receipt. */
export function proposeVillageConduct(
  context: VillagePrincipleContext,
  raw: unknown,
  draw: unknown,
): Result<VillageConductProposal, VillagePrincipleError> {
  const lottery = lotterySchema.safeParse(draw);
  if (!lottery.success) return err({ code: "INVALID_DRAW" });
  const comparison = assessVillagePrinciple(context, raw);
  if (!comparison.ok) return comparison;
  const drawn = drawConduct(comparison.value.panel, lottery.data);
  if (!drawn.ok) return drawn;
  const violates = drawn.value.receipt.outcome === comparison.value.conflict.group;
  const proposal = { ...comparison.value, ...drawn.value, violates };
  if (!consistent(context.proposals, proposal)) return err({ code: "INVALID_DRAW" });
  return ok(proposal);
}
