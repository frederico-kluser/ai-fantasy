/** Close a hold with a physical debit, reasoned losses, credits and machine wear. */
import { BP_SCALE, div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { take } from "./economy-lots.ts";
import { reconciled } from "./economy-opening.ts";
import type { EconomyLot, LotPortion } from "./economy-types.ts";
import { WEAR, post } from "./production-input.ts";
import { RECIPES } from "./production-schema.ts";
import type {
  Job,
  ProductionError,
  ProductionOutput,
  ProductionRecord,
  Workshop,
} from "./production-types.ts";

function yields(state: Workshop, job: Job, batches: number): ProductionOutput[] {
  if (batches === 0) return [];
  const { recipe, output: lot } = job.shift.order;
  const { grain, flour, bran, food } = state.plan.resources;
  if (recipe === "HARVEST") {
    const amount = state.plan.source.yield * batches;
    return amount > 0 ? [{ lot, resource: grain, amount }] : [];
  }
  if (recipe === "BAKE") return [{ lot, resource: food, amount: 7 * batches }];
  return [
    { lot, resource: flour, amount: 8 * batches },
    { lot: lot + 1, resource: bran, amount: batches },
  ];
}

function measure(job: Job) {
  const { shift, carried, reserved, capacity } = job;
  const { input, minutes: needed } = RECIPES[shift.order.recipe];
  const minutes = div(shift.until - shift.from, 60);
  const total = minutes + carried;
  const batches = Math.min(div(reserved, input), div(total, needed), capacity);
  const consumed = input * batches;
  const discarded = shift.order.stop?.loss ?? 0;
  const released = reserved - consumed - discarded;
  const partial = released >= input && capacity > batches && discarded === 0;
  const progress = partial ? total % needed : 0;
  return { minutes, batches, consumed, discarded, released, progress };
}

function debit(state: Workshop, job: Job, lot: EconomyLot, amount: number): LotPortion[] | null {
  const { reservation, reserved, shift, operations } = job;
  if (reservation === null || amount > lot.amount) return null;
  if (!post(state, shift.until, operations, { kind: "RELEASE", reservation, quantity: reserved }))
    return null;
  if (amount === 0) return [];
  const { account, resource } = lot;
  if (!post(state, shift.until, operations, { kind: "LOSS", account, resource, amount }))
    return null;
  const { taken, rest } = take(lot, amount);
  if (amount === lot.amount) state.lots.delete(lot.id);
  else state.lots.set(lot.id, { ...lot, amount: lot.amount - amount, origins: rest });
  return taken;
}

function credit(
  state: Workshop,
  job: Job,
  input: EconomyLot | undefined,
  output: ProductionOutput,
) {
  const { account, place, worker: author, until: at } = job.shift;
  const { lot: id, resource, amount } = output;
  const holder = state.ledger.accounts.find((row) => row.account === account)?.holder;
  if (
    !holder ||
    !post(state, at, job.operations, { kind: "PRODUCTION", account, resource, amount })
  )
    return false;
  state.lots.set(id, {
    id,
    resource,
    account,
    amount,
    place,
    author,
    holder,
    unit: "KILOGRAM",
    origins: [{ root: id, amount }],
    quality: input?.quality ?? BP_SCALE,
    condition: input?.condition ?? BP_SCALE,
    until: input?.until ?? null,
  });
  return true;
}

function consume(
  state: Workshop,
  job: Job,
  input: EconomyLot | undefined,
  calculation: ReturnType<typeof measure>,
) {
  const { order } = job.shift;
  const amount = calculation.consumed + calculation.discarded;
  if (order.recipe === "HARVEST") {
    state.sourceRemaining -= amount;
    return [];
  }
  const tool = state.tools.get(order.tool);
  if (!tool || !input) return null;
  const condition = tool.condition - WEAR * calculation.batches;
  state.tools.set(tool.id, { ...tool, condition });
  return debit(state, job, input, amount);
}

function record(
  state: Workshop,
  job: Job,
  calculation: ReturnType<typeof measure>,
  origins: LotPortion[],
  outputs: ProductionOutput[],
) {
  const { order, ...assignment } = job.shift;
  const { work, recipe } = order;
  const { carried, capacity, reserved, operations } = job;
  const produced = outputs.reduce((sum, row) => sum + row.amount, 0);
  const row: ProductionRecord = {
    ...assignment,
    ...calculation,
    recipe,
    work,
    carried,
    capacity,
    reserved,
    operations,
    input: order.recipe === "HARVEST" ? state.plan.source.id : order.lot,
    tool: order.recipe === "HARVEST" ? null : order.tool,
    resumed: order.resume ?? null,
    waste: calculation.consumed - produced,
    origins,
    outputs,
  };
  state.journal.push(row);
  if (row.progress > 0) state.progress.set(work, row);
  state.active.delete(work);
}

/** A failed debit, credit or reconciliation discards the entire private replay. */
export function close(state: Workshop, job: Job): Result<null, ProductionError> {
  const { order } = job.shift;
  const { work } = order;
  const calculation = measure(job);
  if (calculation.released < 0) return err({ code: "INVALID_LOSS", work });
  const input = order.recipe === "HARVEST" ? undefined : state.lots.get(order.lot);
  const outputs = yields(state, job, calculation.batches);
  const origins = consume(state, job, input, calculation);
  if (!origins || !outputs.every((output) => credit(state, job, input, output))) {
    return err({ code: "LEDGER_FAILURE", work });
  }
  if (state.sourceRemaining < 0 || !reconciled(state)) return err({ code: "UNBALANCED", work });
  record(state, job, calculation, origins, outputs);
  return ok(null);
}
