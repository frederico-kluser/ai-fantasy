/** Closed inputs and private replay output for bilateral credit (ECO-06, ADR 0082). */
import { z } from "zod";
import type { Result } from "../domain/result.ts";
import type { DeepReadonly } from "../presets/primitives.ts";
import type { Instant } from "./calendar.ts";
import type { VillageExchange, VillageDisbursement } from "./exchanges.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";
import type { LedgerReservationId, VillageLedger } from "./ledger-types.ts";
import type { VillageRiskPanel } from "./risk.ts";
import type { AccountId, OperationId, ResourceId } from "./transaction-types.ts";

function id<T extends number>() {
  return z.uint32().transform((n) => (n + 0) as T);
}
const instant = id<Instant>();
const operation = id<OperationId>();
const positive = z.uint32().positive();
const party = z.strictObject({ account: id<AccountId>(), resident: id<ResidentId>() });
const guarantee = z.strictObject({
  resource: id<ResourceId>(),
  quantity: positive,
  reserve: operation,
  release: operation,
});
const terms = z.strictObject({ id: positive, due: instant, amount: positive, charge: z.uint32() });
const policy = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("CASH") }),
  z.strictObject({ kind: z.literal("FIXED"), limit: z.uint32() }),
  z.strictObject({ kind: z.literal("KNOWN"), limit: z.uint32() }),
]);

export const proposalSchema = z.strictObject({
  formatVersion: z.literal(1),
  creditor: party,
  debtor: party,
  task: z.uint32(),
  policy,
  guarantee: guarantee.nullable(),
  installments: z.array(terms).min(1).max(120),
});
const change = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("EXTEND"), due: instant }),
  z.strictObject({ kind: z.literal("FORGIVE"), amount: positive }),
]);
const event = { id: operation, at: instant, actor: id<ResidentId>() };
const installment = { ...event, installment: positive };
const action = z.discriminatedUnion("kind", [
  z.strictObject({
    ...event,
    kind: z.literal("ASSENT"),
    proposal: operation.nullable(),
    seal: z.string().regex(/^[0-9a-f]{16}$/),
  }),
  z.strictObject({ ...event, kind: z.literal("FUND") }),
  z.strictObject({ ...installment, kind: z.literal("CHARGE") }),
  z.strictObject({ ...installment, kind: z.literal("COLLECT") }),
  z.strictObject({ ...installment, kind: z.literal("PAY"), amount: positive }),
  z.strictObject({ ...event, kind: z.literal("ESTIMATE"), amount: z.uint32() }),
  z.strictObject({ ...installment, kind: z.literal("PROPOSE"), revision: positive, change }),
  z.strictObject({ ...event, kind: z.literal("AMEND"), proposal: operation }),
]);
export const creditSchema = z.strictObject({
  formatVersion: z.literal(1),
  proposal: proposalSchema,
  until: instant,
  actions: z.array(action).max(4096),
});

/** A checked local meeting and the creditor's own MEN-04 evaluation at the offer. */
export interface VillageCreditContext {
  readonly ledger: VillageLedger;
  readonly foundation: VillageFoundation;
  readonly exchange: VillageExchange;
  readonly place: number;
  readonly mandates: readonly { readonly account: number; readonly resident: number }[];
  readonly risk: VillageRiskPanel;
  readonly archive: unknown;
}
export type VillageCreditProposal = z.input<typeof proposalSchema>;
export type VillageCreditRequest = z.input<typeof creditSchema>;
export type Proposal = z.output<typeof proposalSchema>;
export type Party = z.output<typeof party>;
export type Action = z.output<typeof action>;
export type Amendment = Extract<Action, { kind: "PROPOSE" }>;
export interface Knowledge {
  cause: number;
  at: Instant;
  signal: "PAID" | "LATE" | "CREDITOR_LOSS" | "DEBTOR_LOSS" | "RUMOR";
}
interface Contract extends Omit<Proposal, "policy" | "task"> {
  at: Instant;
  fact: VillageFactId;
  meeting: VillageFactId;
  currency: ResourceId;
  principal: number;
  due: Instant;
}
interface Offer {
  terms: Contract;
  seal: string;
  policy: Proposal["policy"];
  risk: { task: number; downside: number; penalty: number; expected: number };
  evidence: Knowledge[];
  free: number;
  exposure: number;
  available: number;
  allowed: boolean;
}
export type VillageCreditOffer = DeepReadonly<Offer>;
export interface VillageCreditError {
  readonly code:
    | "INVALID_CREDIT"
    | "INVALID_CONTEXT"
    | "UNPROVEN_OFFER"
    | "NO_AUTHORITY"
    | "INVALID_TERMS"
    | "OPERATION_CONFLICT"
    | "INVALID_ACTION"
    | "STALE_TERMS"
    | "LIMIT_EXCEEDED"
    | "LEDGER_FAILURE";
  readonly operation?: OperationId;
}
export type Outcome<T> = Result<T, VillageCreditError>;
export interface Installment extends z.output<typeof terms> {
  revision: number;
  charged: number;
  chargeBalance: number;
  paid: number;
  forgiven: number;
  outstanding: number;
}
interface Version {
  operation: OperationId;
  previous: number | null;
  at: Instant;
  terms: Installment;
}
interface Miss {
  installment: number;
  revision: number;
  due: Instant;
  amount: number;
}
interface Balance {
  creditorCash: number;
  debtorCash: number;
  right: number;
  debt: number;
  creditorNet: number;
  debtorNet: number;
}
interface RecordRow {
  action: Action;
  result: "APPLIED" | "REFUSED";
  before: Balance;
  after: Balance;
}
interface Book {
  formatVersion: 1;
  offer: VillageCreditOffer;
  ledger: VillageLedger;
  proof: VillageDisbursement | null;
  guarantee: LedgerReservationId | null;
  installments: Installment[];
  versions: Version[];
  misses: Miss[];
  estimate: number | null;
  journal: RecordRow[];
}
export type VillageCreditBook = DeepReadonly<
  Book & {
    balance: Balance;
    status: "PROPOSED" | "AUTHORIZED" | "OPEN" | "OVERDUE" | "SETTLED";
  }
>;
export interface Draft extends Book {
  approvals: Map<OperationId | null, Set<ResidentId>>;
  proposals: Map<OperationId, Amendment>;
}
