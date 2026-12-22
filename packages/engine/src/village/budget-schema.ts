/** Strict household requests, private basket choices and auditable receipts (ADR 0071). */
import { z } from "zod";
import { BP_SCALE } from "../domain/math.ts";
import type { Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { VillageHousing } from "./housing-types.ts";
import type { HouseholdId, ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";
import type { ObligationId, VillageLedger } from "./ledger-types.ts";
import type { VillageLeisure } from "./leisure-schema.ts";
import type { VillageMarket } from "./market-profile.ts";
import type { WageRecord } from "./payroll-types.ts";
import type { AccountId, OperationId, ResourceId } from "./transaction-types.ts";
import type { VillageVisits } from "./visits-types.ts";

export const MAX_OFFERS = 12;
function id<T extends number>() {
  return z.uint32().transform((n) => (n + 0) as T);
}
const positive = z.uint32().positive();
const weights = z.int().min(1).max(BP_SCALE);
const resident = id<ResidentId>();
const account = id<AccountId>();
const operationId = id<OperationId>();
const portion = z.strictObject({ resident, units: weights, importance: weights, halfSat: weights });
const common = {
  eventId: id<VillageFactId>(),
  proposer: resident,
  operationId,
  vendor: account,
  price: positive,
  portions: z.array(portion).min(1).max(300),
};
const proposal = z.discriminatedUnion("kind", [
  z.strictObject({ ...common, kind: z.literal("MEAL") }),
  z.strictObject({
    ...common,
    kind: z.literal("SHARED"),
    resource: id<ResourceId>(),
    quantity: positive,
  }),
]);
const authority = z.strictObject({ resident, limit: id<number>() });
const repayment = z.strictObject({ operationId, obligation: id<ObligationId>(), amount: positive });
const home = z.strictObject({ place: id<VillagePlaceId>(), vendor: account, operationId });
export const budgetSchema = z
  .strictObject({
    formatVersion: z.literal(1),
    household: id<HouseholdId>(),
    account,
    currency: id<ResourceId>(),
    food: id<ResourceId>().optional(),
    from: id<Instant>(),
    at: id<Instant>(),
    authorizations: z.array(authority).max(300),
    housing: home.nullable(),
    payments: z.array(repayment).max(300),
    offers: z.array(proposal).max(MAX_OFFERS),
  })
  .refine((row) => row.from <= row.at);

export type VillageBudgetRequest = z.input<typeof budgetSchema>;
export type Plan = z.output<typeof budgetSchema>;
export type Portion = z.output<typeof portion>;

/** Previously validated household records. Only authorized personal drafts may be supplied. */
export interface VillageBudgetContext {
  readonly foundation: VillageFoundation;
  readonly ledger: VillageLedger;
  readonly housing?: VillageHousing;
  readonly wages?: readonly WageRecord[];
  readonly market?: VillageMarket;
  readonly visits?: VillageVisits;
  readonly leisure?: readonly VillageLeisure[];
}

export type BudgetError = {
  readonly code:
    | "INVALID_BUDGET"
    | "INVALID_CONTEXT"
    | "INVALID_ACCOUNT"
    | "INVALID_INCOME"
    | "INVALID_MARKET"
    | "INVALID_LEISURE"
    | "INVALID_HOUSING"
    | "INVALID_PAYMENT"
    | "DUPLICATE_OPERATION"
    | "LEDGER_FAILURE"
    | "AMOUNT_OVERFLOW";
};
export type BudgetResult<T> = Result<T, BudgetError>;
export type Kind = "MEAL" | "SHARED" | "LEISURE";
export interface Candidate {
  readonly kind: Kind;
  readonly eventId: VillageFactId;
  readonly proposer: ResidentId;
  readonly operationId: OperationId | null;
  readonly vendor: AccountId | null;
  readonly price: number;
  readonly resource: ResourceId | null;
  readonly quantity: number;
  readonly portions: readonly Portion[];
  readonly leisure: VillageLeisure | null;
}
export interface BudgetAlternative {
  readonly events: readonly VillageFactId[];
  readonly food: number;
  readonly score: number;
  readonly cost: number;
}
export interface BudgetDecision {
  readonly eventId: VillageFactId;
  readonly proposer: ResidentId;
  readonly kind: Kind;
  readonly price: number;
  readonly operationId: OperationId | null;
  readonly delivery: OperationId | null;
  readonly consumption: OperationId | null;
  readonly alternative: BudgetAlternative;
}
export interface BudgetBenefit {
  readonly eventId: VillageFactId | null;
  readonly operationId: OperationId | null;
  readonly kind: Kind | "HOUSING";
  readonly resident: ResidentId;
  readonly units: number;
  readonly points: number;
  readonly cost: number;
}
export interface BudgetPayment {
  readonly obligation: ObligationId;
  readonly operationId: OperationId | null;
  readonly requested: number;
  readonly paid: number;
  readonly remaining: number;
}
export interface BudgetHousing {
  readonly place: VillagePlaceId | null;
  readonly status: "NONE" | "UNAVAILABLE" | "PAID" | "SHORTFALL";
  readonly operationId: OperationId | null;
  readonly projected: number;
  readonly paid: number;
  readonly remaining: number;
  readonly occupants: readonly ResidentId[];
}
export interface BudgetIncome {
  readonly earned: number;
  readonly income: number;
  readonly arrears: number;
  readonly credit: number;
  readonly priorPrincipal: number;
  /** ECO-06 payments applied to charges, absent on old principal-only windows. */
  readonly priorCharges?: number;
  readonly stockPurchases: number;
  readonly stockSales: number;
}
export interface BudgetCash extends BudgetIncome {
  readonly opening: number;
  readonly reserved: number;
  readonly available: number;
  readonly principal: number;
  readonly consumption: number;
  readonly savings: number;
  readonly closing: number;
}
export interface BudgetRefusal {
  readonly eventId: VillageFactId;
  readonly reason: "NO_CASH" | "NO_STOCK" | "LIMIT" | "OUTRANKED";
}
export interface BudgetPreference {
  readonly resident: ResidentId;
  readonly events: readonly VillageFactId[];
  readonly points: number;
}

/** The sole combined result. Never adopt a competing PSI-07 ledger on top of this book. */
export interface VillageBudget {
  readonly formatVersion: 1;
  readonly household: HouseholdId;
  readonly account: AccountId;
  readonly currency: ResourceId;
  readonly from: Instant;
  readonly at: Instant;
  readonly score: number;
  readonly ledger: VillageLedger;
  readonly visits: VillageVisits | null;
  readonly nextOperation: OperationId | null;
  readonly cash: BudgetCash;
  readonly housing: BudgetHousing;
  readonly payments: readonly BudgetPayment[];
  readonly benefits: readonly BudgetBenefit[];
  readonly decisions: readonly BudgetDecision[];
  readonly preferences: readonly BudgetPreference[];
  readonly refused: readonly BudgetRefusal[];
}
