/** Employment and household claims over actual workshop service (ECO-03, ADR 0062). */
import { div } from "../domain/math.ts";
import { err, type Result } from "../domain/result.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import { closePayroll } from "./payroll-close.ts";
import { planService } from "./payroll-hours.ts";
import { openPayroll } from "./payroll-open.ts";
import type { PayrollContext, PayrollError, VillagePayroll } from "./payroll-types.ts";
import { processWorkshop } from "./production-run.ts";

export { PAYROLL_FORMAT_VERSION, type PayrollRequest } from "./payroll-schema.ts";
export type {
  EmploymentContract,
  PayrollActivity,
  PayrollBalance,
  PayrollContext,
  PayrollError,
  VillagePayroll,
  WageRecord,
} from "./payroll-types.ts";

/**
 * Reconstruct one day of confirmed employment. Work and entitlement do not depend
 * on cash. Monetary receipts cover only the complete minutes actually paid.
 * A stopped or dismissed worker retains every claim already accrued.
 */
export function runVillagePayroll(
  ctx: PayrollContext,
  raw: unknown,
): Result<VillagePayroll, PayrollError> {
  const opened = openPayroll(ctx, raw);
  if (!opened.ok) return opened;
  const draft = opened.value;
  if (!planService(draft, ctx.visits)) return err({ code: "INVALID_SHIFT" });
  const production = processWorkshop(
    draft.shop,
    draft.shifts,
    div(ctx.life.instant, SECONDS_PER_DAY),
  );
  if (!production.ok) return production;
  return closePayroll(draft, production.value);
}
