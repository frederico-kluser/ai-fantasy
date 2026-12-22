/** Material and machine holds for the current effective interval of a shift. */
import { div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import type { EconomyTool } from "./economy-types.ts";
import { runLedgerOrders } from "./ledger-orders.ts";
import { freeBalanceOf } from "./ledger-query.ts";
import type { LedgerOrder, LedgerReceipt } from "./ledger-types.ts";
import { RECIPES } from "./production-schema.ts";
import type {
  Allocation,
  ProductionError,
  ProductionRecord,
  ProductionRefusal,
  Shift,
  Workshop,
} from "./production-types.ts";
import { TRANSACTION_INT_MAX, type OperationId } from "./transaction-types.ts";

export const WEAR = 1000;
type Refusal = ProductionRefusal["reason"];
type Stock = Omit<Allocation, "reservation">;
type Movement = Extract<
  LedgerOrder,
  { kind: "RESERVE" | "RELEASE" | "LOSS" | "PRODUCTION" | "TRANSFER" }
>;
type WithoutId<T> = T extends Movement ? Omit<T, "operationId"> : never;

/** Use distinct, monotonically increasing ids after the opening and promised wages. */
export function post(
  state: Workshop,
  at: Instant,
  operations: OperationId[],
  line: WithoutId<Movement>,
): LedgerReceipt | null {
  if (state.nextOperation > TRANSACTION_INT_MAX) return null;
  const operationId = state.nextOperation as OperationId;
  const posted = runLedgerOrders(state.ledger, { instant: at, orders: [{ ...line, operationId }] });
  if (!posted.ok) return null;
  const receipt = posted.value.issued[0];
  if (receipt?.status !== "APPLIED") return null;
  state.ledger = posted.value.ledger;
  state.nextOperation += 1;
  operations.push(operationId);
  return receipt;
}

function toolAccess(tool: EconomyTool, shift: Shift) {
  const { use } = tool;
  if (!use || use.until <= shift.from) return tool.custodian === shift.worker;
  return use.holder === shift.worker && use.from <= shift.from && use.until >= shift.until;
}

function held(state: Workshop, lot: number | null) {
  let quantity = 0;
  for (const active of state.active.values()) {
    const { order } = active.shift;
    const input = order.recipe === "HARVEST" ? null : order.lot;
    if (input === lot) quantity += active.reserved;
  }
  return quantity;
}

function natural(state: Workshop, shift: Shift): Stock | Refusal {
  const { source } = state.plan;
  if (shift.place !== source.place || shift.account !== source.account) return "INSUFFICIENT_STOCK";
  if (shift.from < source.from || shift.until > source.until) return "OUT_OF_SEASON";
  const quantity = state.sourceRemaining - held(state, null);
  return {
    reserved: Math.min(quantity, shift.order.requested),
    capacity: div(quantity, RECIPES.HARVEST.input),
  };
}

function physical(state: Workshop, shift: Shift, lotId: number): number {
  const { resources } = state.plan;
  const resource = shift.order.recipe === "MILL" ? resources.grain : resources.flour;
  const lot = state.lots.get(lotId);
  if (
    !lot ||
    lot.resource !== resource ||
    lot.place !== shift.place ||
    lot.account !== shift.account
  )
    return 0;
  if (lot.condition === 0 || (lot.until !== null && lot.until <= shift.until)) return 0;
  const free = freeBalanceOf(state.ledger, lot.account, resource);
  return Math.min(free, lot.amount - held(state, lotId), shift.order.requested);
}

function inspect(state: Workshop, shift: Shift): Stock | Refusal {
  const { order } = shift;
  if (order.recipe === "HARVEST") return natural(state, shift);
  const tool = state.tools.get(order.tool);
  if (!tool || tool.place !== shift.place || !toolAccess(tool, shift)) return "NO_TOOL";
  if (tool.condition < WEAR) return "NO_CAPACITY";
  return { capacity: div(tool.condition, WEAR), reserved: physical(state, shift, order.lot) };
}

function compatible(record: ProductionRecord, shift: Shift) {
  const { order } = shift;
  if (
    record.recipe !== order.recipe ||
    record.account !== shift.account ||
    record.worker !== shift.worker
  )
    return false;
  return order.recipe === "HARVEST" || (order.tool === record.tool && order.lot === record.input);
}

function reserve(
  state: Workshop,
  shift: Shift,
  stock: Stock,
  operations: OperationId[],
): Allocation | null {
  if (shift.order.recipe === "HARVEST") return { ...stock, reservation: null };
  const resource =
    shift.order.recipe === "MILL" ? state.plan.resources.grain : state.plan.resources.flour;
  const receipt = post(state, shift.from, operations, {
    kind: "RESERVE",
    account: shift.account,
    resource,
    quantity: stock.reserved,
  });
  if (!receipt || receipt.reservation === null) return null;
  return { ...stock, reservation: receipt.reservation };
}

function priorStage(
  state: Workshop,
  shift: Shift,
): Result<ProductionRecord | null, ProductionError> {
  const { work, stop, requested, resume } = shift.order;
  if ((stop?.loss ?? 0) > requested) return err({ code: "INVALID_LOSS", work });
  const prior = resume === undefined ? null : state.progress.get(resume);
  if (prior === undefined || (prior && !compatible(prior, shift)))
    return err({ code: "INVALID_RESUME", work });
  return ok(prior);
}

/** A refused attempt leaves a previous partial stage available for a later request. */
export function begin(state: Workshop, shift: Shift): Result<null, ProductionError> {
  const { work, recipe } = shift.order;
  const stage = priorStage(state, shift);
  if (!stage.ok) return stage;
  const prior = stage.value;
  const stock = inspect(state, shift);
  if (typeof stock === "string" || stock.reserved < RECIPES[recipe].input) {
    const reason = typeof stock === "string" ? stock : "INSUFFICIENT_STOCK";
    state.refused.push({ work, at: shift.from, reason });
    return ok(null);
  }
  const operations: OperationId[] = [];
  const allocation = reserve(state, shift, stock, operations);
  if (!allocation) return err({ code: "LEDGER_FAILURE", work });
  if (prior) state.progress.delete(prior.work);
  state.active.set(work, { ...allocation, shift, operations, carried: prior?.progress ?? 0 });
  return ok(null);
}
