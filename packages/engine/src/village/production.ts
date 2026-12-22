/** Work, low-season yields and conservation of the grain chain (ECO-02, ADR 0058). */
import { ok, type Result } from "../domain/result.ts";
import type { EconomyContext } from "./economy-types.ts";
import { prepareWorkshop } from "./production-plan.ts";
import { processWorkshop } from "./production-run.ts";
import type { ProductionError, VillageProduction } from "./production-types.ts";

export { PRODUCTION_FORMAT_VERSION, type ProductionRequest } from "./production-schema.ts";
export type {
  ProductionError,
  ProductionOutput,
  ProductionRecord,
  ProductionRefusal,
  ProductionSchedule,
  VillageProduction,
} from "./production-types.ts";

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
  const result = processWorkshop(state, shifts, day);
  return result.ok ? ok({ ...result.value, schedules, pending }) : result;
}
