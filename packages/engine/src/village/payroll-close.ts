/** Monetary settlement and simultaneous liability/receivable recognition (ECO-03). */
import { div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { freeBalanceOf } from "./ledger-query.ts";
import { isLedgerInt } from "./ledger-shared.ts";
import type {
  EmploymentContract,
  PayrollActivity,
  PayrollBalance,
  PayrollDraft,
  PayrollError,
  VillagePayroll,
  WageRecord,
} from "./payroll-types.ts";
import { post } from "./production-input.ts";
import type { ProductionRecord } from "./production-types.ts";
import type { AccountId, ResourceId } from "./transaction-types.ts";

type Sheet = Map<string, PayrollBalance>;

function accrue(
  sheet: Sheet,
  account: AccountId,
  resource: ResourceId,
  side: "payable" | "receivable",
  amount: number,
) {
  const key = [account, resource].join("/");
  const balance = sheet.get(key) ?? { account, resource, payable: 0, receivable: 0 };
  const total = balance[side] + amount;
  if (!isLedgerInt(total)) return false;
  sheet.set(key, { ...balance, [side]: total });
  return true;
}

function recordDebt(sheet: Sheet, row: WageRecord) {
  const { employer, household, currency, arrears } = row;
  if (arrears === 0) return true;
  return (
    accrue(sheet, employer, currency, "payable", arrears) &&
    accrue(sheet, household, currency, "receivable", arrears)
  );
}

function pay(
  draft: PayrollDraft,
  row: PayrollActivity,
  contract: EmploymentContract,
): Result<WageRecord, PayrollError> {
  const { worker, employer, household, currency, perMinute } = contract;
  const { shop, payday: at } = draft;
  const { work, minutes } = row;
  const earned = perMinute * minutes;
  if (!isLedgerInt(earned)) return err({ code: "AMOUNT_OVERFLOW", work });
  const free = freeBalanceOf(shop.ledger, employer, currency);
  const paidMinutes = Math.min(minutes, div(free, perMinute));
  const paid = paidMinutes * perMinute;
  const transfer = {
    kind: "TRANSFER",
    from: employer,
    to: household,
    resource: currency,
    amount: paid,
  } as const;
  const receipt = paid === 0 ? null : post(shop, at, [], transfer);
  if (paid > 0 && !receipt) return err({ code: "LEDGER_FAILURE", work });
  return ok({
    contract: contract.id,
    work,
    worker,
    employer,
    household,
    currency,
    at,
    minutes,
    paidMinutes,
    earned,
    paid,
    arrears: earned - paid,
    operationId: receipt?.operationId ?? null,
  });
}

/** A missing input is a refusal of service, even though the shift was booked. */
function realized(rows: PayrollActivity[], production: VillagePayroll["production"]) {
  const refused = new Set(production.refused.map((row) => row.work));
  return rows.map((row): PayrollActivity =>
    refused.has(row.work)
      ? { ...row, seconds: 0, minutes: 0, workedUntil: row.from, reason: "MATERIAL" }
      : row,
  );
}

interface Closing {
  readonly wages: WageRecord[];
  readonly outstanding: PayrollBalance[];
}

function entitlement(
  draft: PayrollDraft,
  row: PayrollActivity | undefined,
  entry: ProductionRecord,
): Result<WageRecord | null, PayrollError> {
  if (!row || row.minutes !== entry.minutes) return err({ code: "INVALID_SHIFT" });
  const contract = draft.contracts.get(row.contract);
  if (!contract) return err({ code: "INVALID_CONTRACT" });
  if (contract.kind === "FAMILY" || entry.minutes === 0) return ok(null);
  return pay(draft, row, contract);
}

function settle(
  draft: PayrollDraft,
  activity: PayrollActivity[],
  production: VillagePayroll["production"],
): Result<Closing, PayrollError> {
  const rows = new Map(activity.map((row) => [row.work, row]));
  const sheet: Sheet = new Map();
  const wages: WageRecord[] = [];
  for (const entry of production.journal) {
    const wage = entitlement(draft, rows.get(entry.work), entry);
    if (!wage.ok) return wage;
    if (!wage.value) continue;
    if (!recordDebt(sheet, wage.value)) return err({ code: "AMOUNT_OVERFLOW", work: entry.work });
    wages.push(wage.value);
  }
  const outstanding = [...sheet.values()].sort(
    (a, b) => a.account - b.account || a.resource - b.resource,
  );
  return ok({ wages, outstanding });
}

/** Only the physical journal supplies payable service. It contains one row per work id. */
export function closePayroll(
  draft: PayrollDraft,
  production: VillagePayroll["production"],
): Result<VillagePayroll, PayrollError> {
  const activity = realized(draft.activity, production);
  const result = settle(draft, activity, production);
  if (!result.ok) return result;
  const { formatVersion, units, offers, replies } = draft.plan;
  return ok({
    formatVersion,
    payday: draft.payday,
    units,
    offers,
    replies,
    contracts: [...draft.contracts.values()].sort((a, b) => a.at - b.at || a.id - b.id),
    activity,
    production,
    ledger: draft.shop.ledger,
    ...result.value,
  });
}
