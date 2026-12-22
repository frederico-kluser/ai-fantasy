/** Work, low-season yields and conservation of the grain chain (ECO-02, ADR 0058). */
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { drawAddress, drawVillage } from "./draws.ts";
import type { EconomyContext } from "./economy-types.ts";
import { close } from "./production-close.ts";
import { begin } from "./production-input.ts";
import { prepareWorkshop } from "./production-plan.ts";
import { RECIPES } from "./production-schema.ts";
import type { ProductionError, Shift, VillageProduction, Workshop } from "./production-types.ts";

export { PRODUCTION_FORMAT_VERSION, type ProductionRequest } from "./production-schema.ts";
export type {
  ProductionError,
  ProductionOutput,
  ProductionRecord,
  ProductionRefusal,
  ProductionSchedule,
  VillageProduction,
} from "./production-types.ts";

function orderedGroups(shifts: readonly Shift[]) {
  const groups = new Map<string, Shift[]>();
  for (const shift of shifts) {
    const key = [shift.from, shift.account, shift.order.recipe].join("/");
    const rows = groups.get(key) ?? [];
    rows.push(shift);
    groups.set(key, rows);
  }
  return [...groups.values()].sort((a, b) => {
    const first = itemAt(a, 0);
    const second = itemAt(b, 0);
    return (
      first.from - second.from ||
      first.account - second.account ||
      RECIPES[first.order.recipe].cause - RECIPES[second.order.recipe].cause
    );
  });
}

// Fisher-Yates within an already canonical group. Address positions belong to this tie only.
function priority(state: Workshop, group: Shift[]): boolean {
  const { from: instant, account: entity, order } = itemAt(group, 0);
  const cause = RECIPES[order.recipe].cause;
  for (let i = group.length - 1; i > 0; i -= 1) {
    const address = drawAddress({
      domain: "TIE_BREAK",
      purpose: 58,
      instant,
      entity,
      cause,
      position: group.length - 1 - i,
    });
    const draw = drawVillage(state.plan.drawKey, address, { kind: "UNIFORM", bound: i + 1 });
    if (!draw.ok) return false;
    const { outcome, receipt } = draw.value;
    state.draws.push(receipt);
    const saved = itemAt(group, i);
    group[i] = itemAt(group, outcome);
    group[outcome] = saved;
  }
  return true;
}

function finish(state: Workshop, through: number): Result<null, ProductionError> {
  const jobs = [...state.active.values()]
    .filter((row) => row.shift.until <= through)
    .sort((a, b) => a.shift.until - b.shift.until || a.shift.order.work - b.shift.order.work);
  for (const job of jobs) {
    const result = close(state, job);
    if (!result.ok) return result;
  }
  return ok(null);
}

function replay(state: Workshop, shifts: Shift[]): Result<null, ProductionError> {
  for (const group of orderedGroups(shifts)) {
    const result = finish(state, itemAt(group, 0).from);
    if (!result.ok) return result;
    if (!priority(state, group)) return err({ code: "DRAW_FAILURE" });
    for (const shift of group) {
      const reservation = begin(state, shift);
      if (!reservation.ok) return reservation;
    }
  }
  return finish(state, Number.MAX_SAFE_INTEGER);
}

/**
 * Reproduce one workshop day from the checked opening, labor offers and work orders.
 * The caller can replay an interrupted prefix by supplying only its effective orders.
 * A structural failure never publishes a partial inventory or ledger.
 */
export function runVillageProduction(
  ctx: EconomyContext,
  raw: unknown,
): Result<VillageProduction, ProductionError> {
  const prepared = prepareWorkshop(ctx, raw);
  if (!prepared.ok) return prepared;
  const { state, shifts, day, schedules, pending } = prepared.value;
  const result = replay(state, shifts);
  if (!result.ok) return result;
  return ok({
    formatVersion: state.plan.formatVersion,
    day,
    sourceRemaining: state.sourceRemaining,
    lots: [...state.lots.values()].sort((a, b) => a.id - b.id),
    tools: [...state.tools.values()].sort((a, b) => a.id - b.id),
    ledger: state.ledger,
    schedules,
    pending,
    journal: state.journal,
    refused: state.refused,
    draws: state.draws,
  });
}
