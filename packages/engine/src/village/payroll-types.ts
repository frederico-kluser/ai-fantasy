/** Service, entitlement and payment are three distinct facts (ECO-03, ADR 0062). */
import type { Instant } from "./calendar.ts";
import type { EconomyContext } from "./economy-types.ts";
import type { HealthRegistry } from "./health-schema.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";
import type { VillageLedger } from "./ledger-types.ts";
import type { VillageNeedsContext, VillageNeedsState } from "./needs-types.ts";
import type { Assignment, JobOffer, PayrollPlan, Unit } from "./payroll-schema.ts";
import type { ProductionError, Shift, VillageProduction, Workshop } from "./production-types.ts";
import type { AccountId, OperationId, ResourceId } from "./transaction-types.ts";

/** Previously checked life, home, visit and opening ledger records of the same village. */
export interface PayrollContext extends EconomyContext, VillageNeedsContext {}

/** Structural journal failures leave the opening records unchanged. */
export interface PayrollError {
  readonly code:
    | ProductionError["code"]
    | "INVALID_PAYROLL"
    | "INVALID_UNIT"
    | "INVALID_OFFER"
    | "INVALID_CONTRACT"
    | "INVALID_WORKER"
    | "INVALID_HEALTH"
    | "DUPLICATE_FACT"
    | "AMOUNT_OVERFLOW";
  readonly work?: VillageFactId;
}

/** The accepted offer survives its termination, including the original rate. */
export interface EmploymentContract extends Omit<JobOffer, "fact" | "at"> {
  readonly id: VillageFactId;
  readonly at: Instant;
  readonly offer: VillageFactId;
  readonly employer: AccountId;
  readonly household: AccountId;
  readonly currency: ResourceId;
  readonly exit: PayrollPlan["exits"][number] | null;
}

/** Service ending causes omit the private health registry and clinical cause. */
export interface PayrollActivity extends Readonly<Assignment> {
  readonly worker: ResidentId;
  readonly unit: number;
  readonly workedUntil: Instant;
  readonly seconds: number;
  readonly minutes: number;
  readonly reason:
    | "COMPLETED"
    | "ABSENT"
    | "UNAVAILABLE"
    | "URGENT"
    | "CARE"
    | "TERMINATED"
    | "INTERRUPTED"
    | "MATERIAL";
}

/** One earning for one work fact. Carried production minutes never accrue again. */
export interface WageRecord {
  readonly contract: VillageFactId;
  readonly work: VillageFactId;
  readonly worker: ResidentId;
  readonly employer: AccountId;
  readonly household: AccountId;
  readonly currency: ResourceId;
  readonly at: Instant;
  readonly minutes: number;
  readonly paidMinutes: number;
  readonly earned: number;
  readonly paid: number;
  readonly arrears: number;
  readonly operationId: OperationId | null;
}

/** Paired views of outstanding claims by ledger account and currency. */
export interface PayrollBalance {
  readonly account: AccountId;
  readonly resource: ResourceId;
  readonly receivable: number;
  readonly payable: number;
}

/** One replay with its production closing, followed by actual monetary transfers. */
export interface VillagePayroll {
  readonly formatVersion: PayrollPlan["formatVersion"];
  readonly payday: Instant;
  readonly units: readonly Unit[];
  readonly offers: readonly JobOffer[];
  readonly replies: readonly PayrollPlan["replies"][number][];
  readonly contracts: readonly EmploymentContract[];
  readonly activity: readonly PayrollActivity[];
  readonly production: Omit<VillageProduction, "pending" | "schedules">;
  readonly ledger: VillageLedger;
  readonly wages: readonly WageRecord[];
  readonly outstanding: readonly PayrollBalance[];
}

export interface PayrollDraft {
  readonly plan: PayrollPlan;
  readonly shop: Workshop;
  readonly payday: Instant;
  readonly members: Map<ResidentId, VillageNeedsState>;
  readonly health: HealthRegistry;
  readonly units: Map<number, Unit>;
  readonly contracts: Map<VillageFactId, EmploymentContract>;
  readonly activity: PayrollActivity[];
  readonly shifts: Shift[];
}
