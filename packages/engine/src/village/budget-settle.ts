/** Publish only a complete, reconciled basket. Price, delivery and use have distinct keys. */
import { err, ok } from "../domain/result.ts";
import { alternativeOf, type Comparison } from "./budget-baskets.ts";
import { post, type Draft } from "./budget-commitments.ts";
import type { BudgetDecision, BudgetResult, Candidate, Plan } from "./budget-schema.ts";
import { TRANSACTION_INT_MAX, type OperationId } from "./transaction-types.ts";
import type { LedgerOrder } from "./ledger-types.ts";

function fresh(draft: Draft): OperationId | null {
  if (draft.nextOperation > TRANSACTION_INT_MAX) return null;
  return draft.nextOperation++ as OperationId;
}
function deliveryOf(draft: Draft, plan: Plan, row: Candidate) {
  const { vendor, resource, quantity: amount } = row;
  if (vendor === null || resource === null) return null;
  const delivery = fresh(draft);
  if (delivery === null) return null;
  const orders: LedgerOrder[] = [
    {
      kind: "TRANSFER",
      operationId: delivery,
      from: vendor,
      to: plan.account,
      resource,
      amount,
    },
  ];
  if (row.kind === "SHARED") return { delivery, consumption: null, orders };
  const consumption = fresh(draft);
  if (consumption === null) return null;
  orders.push({ kind: "LOSS", operationId: consumption, account: plan.account, resource, amount });
  return { delivery, consumption, orders };
}

function purchase(
  draft: Draft,
  plan: Plan,
  row: Candidate,
): BudgetResult<Pick<BudgetDecision, "delivery" | "consumption">> {
  const { price, operationId, vendor } = row;
  const at = row.leisure?.until ?? plan.at;
  const orders: LedgerOrder[] = [];
  if (price > 0) {
    if (operationId === null || vendor === null) return err({ code: "LEDGER_FAILURE" });
    orders.push({
      kind: "TRANSFER",
      operationId,
      from: plan.account,
      to: vendor,
      resource: plan.currency,
      amount: price,
    });
  }
  const goods = row.leisure
    ? { delivery: null, consumption: null, orders: [] }
    : deliveryOf(draft, plan, row);
  if (!goods) return err({ code: "AMOUNT_OVERFLOW" });
  if (!post(draft, at, [...orders, ...goods.orders])) return err({ code: "LEDGER_FAILURE" });
  return ok({ delivery: goods.delivery, consumption: goods.consumption });
}

/** Commit purchases at the cutoff, then personal charges when their activity actually ends. */
export function settleBasket(
  draft: Draft,
  plan: Plan,
  winners: Comparison,
): BudgetResult<BudgetDecision[]> {
  const rows = winners.selected.rows.toSorted(
    (a, b) =>
      (a.leisure?.until ?? plan.at) - (b.leisure?.until ?? plan.at) || a.eventId - b.eventId,
  );
  const decisions: BudgetDecision[] = [];
  for (const row of rows) {
    const result = purchase(draft, plan, row);
    if (!result.ok) return result;
    const { eventId, kind, proposer, price, operationId } = row;
    decisions.push({
      eventId,
      kind,
      proposer,
      price,
      operationId,
      ...result.value,
      alternative: alternativeOf(winners, eventId),
    });
  }
  return ok(decisions.sort((a, b) => a.eventId - b.eventId));
}
