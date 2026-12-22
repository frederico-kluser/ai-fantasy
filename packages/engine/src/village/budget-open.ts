/** Membership, account authority, offer consistency and operation namespaces. */
import { err, ok } from "../domain/result.ts";
import { canonicalize } from "../session/canonical.ts";
import { leisureOption } from "./budget-leisure.ts";
import {
  MAX_OFFERS,
  type BudgetResult,
  type Candidate,
  type Plan,
  type VillageBudgetContext,
} from "./budget-schema.ts";
import { checkVillageFoundation } from "./foundation-check.ts";
import { checkVillageHousing } from "./housing-check.ts";
import type { ResidentId } from "./ids.ts";
import { checkVillageLedger } from "./ledger-check.ts";
import type { AccountId, OperationId } from "./transaction-types.ts";
import { checkVillageVisits } from "./visits-check.ts";

function consistentCut(ctx: VillageBudgetContext, plan: Plan) {
  if (ctx.visits && !checkVillageVisits(ctx.foundation, ctx.visits).ok) return false;
  let last: number = plan.at;
  for (const trial of ctx.leisure ?? []) if (trial.chosen) last = Math.max(last, trial.until);
  return !(ctx.market?.pending.some((row) => row.at <= last) ?? false);
}

function correctOrigin(ctx: VillageBudgetContext, plan: Plan) {
  const { foundation, ledger, housing } = ctx;
  if (!checkVillageFoundation(foundation).ok || !checkVillageLedger(ledger).ok) return false;
  if (housing && !checkVillageHousing(foundation, housing).ok) return false;
  if (
    ledger.instant > plan.at ||
    canonicalize(foundation.calendar) !== canonicalize(ledger.calendar)
  )
    return false;
  return ledger.resources.some((row) => row.resource === plan.currency && row.kind === "CURRENCY");
}
function membersOf(ctx: VillageBudgetContext, plan: Plan) {
  const holder = ctx.ledger.accounts.find((row) => row.account === plan.account)?.holder;
  if (holder?.kind !== "HOUSEHOLD" || holder.household !== plan.household) return null;
  const members = new Set(
    ctx.foundation.residences
      .filter((row) => row.household === plan.household)
      .map((row) => row.resident),
  );
  if (members.size === 0) return null;
  const ids = plan.authorizations.map((row) => row.resident);
  if (new Set(ids).size !== ids.length || !ids.every((id) => members.has(id))) return null;
  return members;
}

/** Distinct accounts of the same household cannot stand on both sides of a sale. */
export function externalAccount(
  ctx: VillageBudgetContext,
  plan: Plan,
  account: AccountId,
): boolean {
  const other = ctx.ledger.accounts.find((row) => row.account === account)?.holder;
  return !!other && (other.kind !== "HOUSEHOLD" || other.household !== plan.household);
}
function purchase(
  ctx: VillageBudgetContext,
  plan: Plan,
  row: Plan["offers"][number],
): Candidate | null {
  const resource = row.kind === "MEAL" ? plan.food : row.resource;
  if (resource === undefined || resource === ctx.market?.grain) return null;
  if (row.kind === "SHARED" && resource === plan.food) return null;
  if (!ctx.ledger.resources.some((item) => item.resource === resource && item.kind === "GOODS"))
    return null;
  const portions = row.portions.sort((a, b) => a.resident - b.resident);
  const quantity = row.kind === "MEAL" ? portions.reduce((n, p) => n + p.units, 0) : row.quantity;
  return { ...row, resource, quantity, portions, leisure: null };
}

function proposals(ctx: VillageBudgetContext, plan: Plan): Candidate[] | null {
  const all: Candidate[] = [];
  for (const row of plan.offers) {
    const candidate = purchase(ctx, plan, row);
    if (!candidate) return null;
    all.push(candidate);
  }
  for (const trial of ctx.leisure ?? []) {
    if (!trial.chosen) continue;
    const candidate = leisureOption(ctx, plan, trial);
    if (!candidate) return null;
    all.push(candidate);
  }
  return all.sort((a, b) => a.eventId - b.eventId);
}

function consistentPortions(
  row: Candidate,
  members: Set<ResidentId>,
  terms: Map<string, string>,
): boolean {
  if (!members.has(row.proposer)) return false;
  const beneficiaries = new Set<ResidentId>();
  for (const p of row.portions) {
    if (!members.has(p.resident) || beneficiaries.has(p.resident)) return false;
    beneficiaries.add(p.resident);
    const key = [row.kind, row.resource, p.resident].join("/");
    const value = [p.importance, p.halfSat].join("/");
    if (terms.has(key) && terms.get(key) !== value) return false;
    terms.set(key, value);
  }
  return true;
}

function consistent(all: Candidate[], members: Set<ResidentId>): boolean {
  const terms = new Map<string, string>();
  const events = new Set(all.map((row) => row.eventId));
  if (events.size !== all.length || all.length > MAX_OFFERS) return false;
  return all.every((row) => consistentPortions(row, members, terms));
}

function nextId(ctx: VillageBudgetContext, plan: Plan, all: Candidate[]): number | null {
  const used = new Set(ctx.ledger.receipts.map((row) => row.operationId));
  const ids: OperationId[] = plan.payments.map((row) => row.operationId);
  if (plan.housing) ids.push(plan.housing.operationId);
  for (const pending of ctx.market?.pending ?? []) ids.push(pending.order.operationId);
  for (const row of all) if (row.operationId !== null) ids.push(row.operationId);
  for (const id of ids) {
    if (used.has(id)) return null;
    used.add(id);
  }
  let max = 0;
  for (const id of used) max = Math.max(max, id);
  return max + 1;
}

export interface Opening {
  readonly members: Set<ResidentId>;
  readonly candidates: Candidate[];
  readonly nextOperation: number;
}

/** Inspect the authoritative opening once before considering any basket. */
export function openBudget(ctx: VillageBudgetContext, plan: Plan): BudgetResult<Opening> {
  if (!correctOrigin(ctx, plan) || !consistentCut(ctx, plan))
    return err({ code: "INVALID_CONTEXT" });
  const members = membersOf(ctx, plan);
  if (!members) return err({ code: "INVALID_ACCOUNT" });
  const candidates = proposals(ctx, plan);
  if (!candidates || !consistent(candidates, members)) return err({ code: "INVALID_BUDGET" });
  const invalid = candidates.some(
    (row) => row.vendor !== null && !externalAccount(ctx, plan, row.vendor),
  );
  if (invalid) return err({ code: "INVALID_ACCOUNT" });
  const nextOperation = nextId(ctx, plan, candidates);
  if (nextOperation === null) return err({ code: "DUPLICATE_OPERATION" });
  return ok({ members, candidates, nextOperation });
}
