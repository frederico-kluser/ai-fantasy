/** Settle the current shelter bill and authorized principal against unreserved currency. */
import { err, ok } from "../domain/result.ts";
import { externalAccount, type Opening } from "./budget-open.ts";
import type {
  BudgetHousing,
  BudgetPayment,
  BudgetResult,
  Plan,
  VillageBudgetContext,
} from "./budget-schema.ts";
import type { Instant } from "./calendar.ts";
import { houseSummary, rightsAt } from "./housing-query.ts";
import { runLedgerOrders } from "./ledger-orders.ts";
import { freeBalanceOf } from "./ledger-query.ts";
import type { LedgerOrder, VillageLedger } from "./ledger-types.ts";
import type { OperationId } from "./transaction-types.ts";

export interface Draft {
  ledger: VillageLedger;
  nextOperation: number;
}
export interface Commitments {
  readonly housing: BudgetHousing;
  readonly payments: BudgetPayment[];
  readonly available: number;
  readonly principal: number;
}

/** Each key must be freshly applied. A repeated receipt cannot stand in for a new delivery. */
export function post(draft: Draft, instant: Instant, orders: LedgerOrder[]): boolean {
  const batch = runLedgerOrders(draft.ledger, { instant, orders });
  if (!batch.ok || batch.value.issued.length !== orders.length) return false;
  if (!batch.value.issued.every((row) => row.status === "APPLIED")) return false;
  draft.ledger = batch.value.ledger;
  return true;
}

function chargesCovered(ctx: VillageBudgetContext, plan: Plan, opening: Opening) {
  if (!ctx.housing) return !plan.housing;
  const billed = plan.housing?.place;
  if (billed !== undefined && ctx.foundation.places[billed]?.kind !== "HOME") return false;
  const charged = new Set(
    ctx.housing.costs.filter((row) => row.amount > 0).map((row) => row.place),
  );
  return !rightsAt(ctx.housing, plan.at).some(
    (row) =>
      row.kind === "OCCUPANCY" &&
      opening.members.has(row.holder) &&
      row.place !== billed &&
      charged.has(row.place),
  );
}

function projected(ctx: VillageBudgetContext, plan: Plan, opening: Opening): BudgetHousing | null {
  if (!chargesCovered(ctx, plan, opening)) return null;
  const empty = { operationId: null, projected: 0, paid: 0, remaining: 0, occupants: [] };
  const bill = plan.housing;
  if (!bill) return { ...empty, status: "NONE", place: null };
  if (!ctx.housing || !externalAccount(ctx, plan, bill.vendor)) return null;
  const { place } = bill;
  const summary = houseSummary(ctx.foundation, ctx.housing, place, plan.at);
  if (!summary) return null;
  const occupants = summary.occupants.filter((id) => opening.members.has(id));
  if (occupants.length === 0) return { ...empty, status: "UNAVAILABLE", place };
  const paid = Math.min(freeBalanceOf(ctx.ledger, plan.account, plan.currency), summary.cost);
  const remaining = summary.cost - paid;
  return {
    place,
    occupants,
    projected: summary.cost,
    paid,
    remaining,
    operationId: paid === 0 ? null : bill.operationId,
    status: remaining === 0 ? "PAID" : "SHORTFALL",
  };
}

function settleHome(draft: Draft, plan: Plan, home: BudgetHousing): boolean {
  if (!plan.housing || home.operationId === null) return true;
  return post(draft, plan.at, [
    {
      kind: "TRANSFER",
      operationId: home.operationId,
      from: plan.account,
      to: plan.housing.vendor,
      resource: plan.currency,
      amount: home.paid,
    },
  ]);
}

function principalPayment(
  draft: Draft,
  plan: Plan,
  row: Plan["payments"][number],
): BudgetPayment | null {
  const { obligation, amount: requested } = row;
  const debt = draft.ledger.obligations.find((item) => item.id === obligation);
  if (debt?.debtor !== plan.account || debt.resource !== plan.currency || debt.outstanding === 0)
    return null;
  const available = freeBalanceOf(draft.ledger, plan.account, plan.currency);
  const paid = Math.min(requested, available, debt.outstanding);
  const operationId: OperationId | null = paid > 0 ? row.operationId : null;
  if (
    operationId !== null &&
    !post(draft, plan.at, [{ kind: "PAYMENT", operationId, obligation, amount: paid }])
  )
    return null;
  return { obligation, operationId, requested, paid, remaining: debt.outstanding - paid };
}

/** Explicit collections are paid by obligation id after housing, without a second loan draw. */
export function settleCommitments(
  draft: Draft,
  ctx: VillageBudgetContext,
  plan: Plan,
  opening: Opening,
): BudgetResult<Commitments> {
  const housing = projected(ctx, plan, opening);
  if (!housing) return err({ code: "INVALID_HOUSING" });
  if (!settleHome(draft, plan, housing)) return err({ code: "LEDGER_FAILURE" });
  const payments: BudgetPayment[] = [];
  const rows = plan.payments.sort((a, b) => a.obligation - b.obligation);
  if (new Set(rows.map((row) => row.obligation)).size !== rows.length)
    return err({ code: "INVALID_PAYMENT" });
  for (const row of rows) {
    const result = principalPayment(draft, plan, row);
    if (!result) return err({ code: "INVALID_PAYMENT" });
    payments.push(result);
  }
  const available = freeBalanceOf(draft.ledger, plan.account, plan.currency);
  const principal = payments.reduce((sum, row) => sum + row.paid, 0);
  return ok({ housing, payments, available, principal });
}
