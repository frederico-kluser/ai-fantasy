/** Physical exits and scheduled monetary orders of VID-02 over LAR-04. */
import { err, ok } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import { runLedgerOrders } from "./ledger-orders.ts";
import type { LedgerOrder, LossOrder, VillageLedger } from "./ledger-types.ts";
import type { NeedsActivity, NeedsOpening } from "./needs-schema.ts";
import type { NeedsConsumption, NeedsResult, VillageNeedsState } from "./needs-types.ts";
import type { OperationId } from "./transaction-types.ts";

/** A caller may schedule a collection only against this account's real obligations. */
export function validCharges(ledger: VillageLedger, opening: NeedsOpening, now: Instant): boolean {
  const used = new Set(ledger.receipts.map((row) => row.operationId));
  for (const charge of opening.charges) {
    if (charge.at <= now || used.has(charge.operationId)) return false;
    const debt = ledger.obligations.find((entry) => entry.id === charge.obligation);
    if (debt?.debtor !== opening.account || debt.resource !== opening.currency) return false;
    used.add(charge.operationId);
  }
  return true;
}

/** Pending collection keys are already spoken for, even before their due instant. */
export function alreadyUsed(state: VillageNeedsState, operation: OperationId): boolean {
  return (
    state.ledger.receipts.some((row) => row.operationId === operation) ||
    state.charges.some((row) => row.operationId === operation)
  );
}

/** Stock and wage effects require a fresh successful receipt. */
export function applyOnce(
  ledger: VillageLedger,
  instant: Instant,
  order: LedgerOrder,
): NeedsResult<VillageLedger> {
  const batch = runLedgerOrders(ledger, { instant, orders: [order] });
  if (!batch.ok) return batch;
  const receipt = batch.value.issued[0];
  if (receipt === undefined) return err({ code: "DUPLICATE_OPERATION" });
  if (receipt.status !== "APPLIED")
    return err({ code: receipt.conflict?.code ?? "OPERATION_CONFLICT" });
  return ok(batch.value.ledger);
}

function consumptionOf(state: VillageNeedsState, action: NeedsActivity): NeedsConsumption | null {
  if (!("operationId" in action)) return null;
  const base = { kind: "LOSS", operationId: action.operationId, account: state.account } as const;
  if (action.activity === "MEAL") {
    return {
      ...base,
      resource: state.food,
      amount: action.portions,
      need: "hunger",
      relief: 1200 * action.portions,
    };
  }
  const water = { ...base, resource: state.water, amount: 1 };
  if (action.activity === "DRINK") return { ...water, need: "thirst", relief: 1800 };
  return { ...water, need: "hygiene", relief: 2000 };
}

interface ConsumptionResult {
  readonly state: VillageNeedsState;
  readonly consumption: NeedsConsumption | null;
}

/** Publish the relief and the debit together, preserving the fractional deficit above zero. */
export function consume(
  state: VillageNeedsState,
  action: NeedsActivity,
): NeedsResult<ConsumptionResult> {
  const consumption = consumptionOf(state, action);
  if (consumption === null) return ok({ state, consumption });
  const { need, relief, ...order }: NeedsConsumption = consumption;
  if (alreadyUsed(state, order.operationId)) return err({ code: "DUPLICATE_OPERATION" });
  const paid = applyOnce(state.ledger, state.life.instant, order satisfies LossOrder);
  if (!paid.ok) return paid;
  const remaining = state.levels[need] - relief;
  const levels = { ...state.levels, [need]: Math.max(0, remaining) };
  const remainders = remaining < 0 ? { ...state.remainders, [need]: 0 } : state.remainders;
  return ok({ state: { ...state, ledger: paid.value, levels, remainders }, consumption });
}

/** A refused scheduled charge has its own receipt and does not cancel a resident's sleep. */
export function collect(state: VillageNeedsState): NeedsResult<VillageNeedsState> {
  const instant = state.life.instant;
  const due = state.charges.filter((row) => row.at === instant);
  const orders = due.map(
    ({ operationId, obligation, amount }) =>
      ({ kind: "PAYMENT", operationId, obligation, amount }) as const,
  );
  const batch = runLedgerOrders(state.ledger, { instant, orders });
  if (!batch.ok) return batch;
  return ok({ ...state, ledger: batch.value.ledger, charges: state.charges.slice(due.length) });
}
