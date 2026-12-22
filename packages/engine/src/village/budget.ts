/** One authoritative spending decision per household and accounting period (ADR 0071). */
import { err, ok } from "../domain/result.ts";
import { compareBaskets, declined, priorities, type Comparison } from "./budget-baskets.ts";
import { shelterBenefits } from "./budget-benefits.ts";
import { settleCommitments, type Commitments, type Draft } from "./budget-commitments.ts";
import { reconcileIncome } from "./budget-income.ts";
import { openBudget, type Opening } from "./budget-open.ts";
import {
  budgetSchema,
  type BudgetIncome,
  type BudgetResult,
  type Plan,
  type VillageBudget,
  type VillageBudgetContext,
} from "./budget-schema.ts";
import { settleBasket } from "./budget-settle.ts";
import { checkVillageLedger } from "./ledger-check.ts";
import { balanceOf, reservedOf } from "./ledger-query.ts";
import { TRANSACTION_INT_MAX, type OperationId } from "./transaction-types.ts";

export type {
  BudgetAlternative,
  BudgetBenefit,
  BudgetCash,
  BudgetDecision,
  BudgetError,
  BudgetHousing,
  BudgetIncome,
  BudgetPayment,
  BudgetPreference,
  BudgetRefusal,
  VillageBudget,
  VillageBudgetContext,
  VillageBudgetRequest,
} from "./budget-schema.ts";

interface Review {
  readonly commitments: Commitments;
  readonly opening: Opening;
  readonly income: BudgetIncome;
  readonly winners: Comparison;
}

function balance(ctx: VillageBudgetContext, plan: Plan, draft: Draft, review: Review) {
  const { commitments, income, winners } = review;
  const { account, currency } = plan;
  const { housing, principal: currentPrincipal, available } = commitments;
  const principal = income.priorPrincipal + currentPrincipal;
  if (!Number.isSafeInteger(principal)) return null;
  const opening = balanceOf(ctx.ledger, account, currency);
  const reserved = reservedOf(ctx.ledger, account, currency);
  const consumption = housing.paid + winners.selected.cost;
  const closing = balanceOf(draft.ledger, account, currency);
  if (closing !== opening - currentPrincipal - consumption || closing < reserved) return null;
  if (!checkVillageLedger(draft.ledger).ok) return null;
  return {
    ...income,
    opening,
    reserved,
    available,
    principal,
    consumption,
    savings: income.income - consumption,
    closing,
  };
}

function close(
  ctx: VillageBudgetContext,
  plan: Plan,
  draft: Draft,
  review: Review,
): BudgetResult<VillageBudget> {
  const { commitments, opening, winners } = review;
  const settled = settleBasket(draft, plan, winners);
  if (!settled.ok) return settled;
  const cash = balance(ctx, plan, draft, review);
  if (!cash) return err({ code: "LEDGER_FAILURE" });
  const { account, currency, household, from, at } = plan;
  const { payments, housing, available } = commitments;
  const { score, visits } = winners.selected;
  const benefits = [...shelterBenefits(housing), ...winners.selected.benefits];
  const refused = declined(winners, opening.candidates, plan, available);
  const nextOperation =
    draft.nextOperation > TRANSACTION_INT_MAX ? null : (draft.nextOperation as OperationId);
  return ok({
    formatVersion: 1,
    account,
    currency,
    household,
    from,
    at,
    score,
    visits,
    ledger: draft.ledger,
    nextOperation,
    cash,
    payments,
    housing,
    benefits,
    refused,
    decisions: settled.value,
    preferences: priorities(winners),
  });
}

/** Reconcile settled income, project shelter, service debt and choose one feasible basket.
 * The authoritative opening stays unchanged. The caller adopts the returned ledger and
 * calendar together, without posting any of the supplied personal drafts a second time.
 */
export function runVillageBudget(
  ctx: VillageBudgetContext,
  raw: unknown,
): BudgetResult<VillageBudget> {
  const parsed = budgetSchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_BUDGET" });
  const plan = parsed.data;
  const opening = openBudget(ctx, plan);
  if (!opening.ok) return opening;
  const income = reconcileIncome(ctx, plan);
  if (!income.ok) return income;
  const draft = { ledger: ctx.ledger, nextOperation: opening.value.nextOperation };
  const commitments = settleCommitments(draft, ctx, plan, opening.value);
  if (!commitments.ok) return commitments;
  const winners = compareBaskets(ctx, plan, opening.value.candidates, commitments.value.available);
  return close(ctx, plan, draft, {
    winners,
    opening: opening.value,
    commitments: commitments.value,
    income: income.value,
  });
}
