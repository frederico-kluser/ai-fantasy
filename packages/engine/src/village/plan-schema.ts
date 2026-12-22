/** Closed personal vocabulary and coordinator inputs for MEN-06 (ADR 0081). */
import { z } from "zod";
import type { DeepReadonly } from "../presets/primitives.ts";
import type { VillageClaimIndex } from "./claims.ts";
import type { LedgerReservation, VillageLedger } from "./ledger.ts";
import {
  outcomeSchema,
  step,
  type VillageOutcomeContext,
  type VillageOutlook,
} from "./outcome-schema.ts";
import {
  riskSchema,
  type VillageRiskContext,
  type VillageRiskPanel,
  type Action,
} from "./risk-schema.ts";

const id = z.uint32();
const positive = id.positive();
const terms = { price: id, payee: id.nullable(), tool: id.nullable() };
export const method = step.extend({
  ...terms,
  owner: id,
  learnedAt: id,
  cause: positive,
  goal: positive,
  requires: positive.nullable(),
  grants: positive.nullable(),
});
const risk = riskSchema.omit({
  formatVersion: true,
  resident: true,
  at: true,
  intelligence: true,
  selfConfidence: true,
});
export const planning = outcomeSchema.omit({ plans: true, detail: true }).extend({
  account: id,
  currency: id,
  cash: id,
  tools: z.array(id).max(6),
  actions: z.array(method).max(6),
  risk,
});

export const booking = z.strictObject({
  formatVersion: z.literal(1),
  resident: id,
  at: id,
  expected: z.string().regex(/^[a-f0-9]{16}$/),
  operation: id.max(4294967291),
});
const attempt = booking.extend({
  ...terms,
  kind: z.literal("ATTEMPT"),
  step: positive,
  from: id,
  freeUntil: id,
  access: z.enum(["OPEN", "DENIED", "CLOSED", "BUSY"]),
  qualified: z.boolean(),
});
export const command = z.discriminatedUnion("kind", [
  attempt,
  booking.extend({ kind: z.enum(["NEWS", "QUIT"]) }),
]);

export type Thought = z.output<typeof planning>;
export type Method = Thought["actions"][number];
export type Request = z.output<typeof command>;
export type Attempt = z.output<typeof attempt>;

/** Versioned knowledge at one private cut. Each action carries the resident's own source. */
export type VillagePlanRequest = z.input<typeof planning>;
/** Accept one authenticated recommendation against the resident's account. */
export type VillagePlanBooking = z.input<typeof booking>;
/** Admit one real step or interrupt the route. Only the coordinator supplies real terms. */
export type VillagePlanCommand = z.input<typeof command>;

export interface Route {
  resident: number;
  at: number;
  account: number;
  currency: number;
  deadline: number;
  goal: number;
  steps: Method[];
}
export type Reason =
  "RESOURCE" | "TIME" | "TERMS" | "PREREQUISITE" | "DENIED" | "CLOSED" | "BUSY" | "NEWS" | "QUIT";
export interface Abandonment {
  at: number;
  goal: number;
  root: number;
  step: number;
  cause: number;
  reason: Reason;
  observed: number | null;
  paid: number;
}
interface Success {
  at: number;
  from: number;
  step: number;
  price: number;
  operation: number | null;
}
export interface Rank extends Action {
  value: number;
}
export interface Exclusion {
  id: number;
  reason: string;
}

/** Private comparison only. A wait or urgent review has no executable route. */
export type VillagePlanDecision = DeepReadonly<{
  formatVersion: 1;
  resident: number;
  at: number;
  baseline: Rank;
  selected: Rank;
  route: Route | null;
  lastAbandoned: Abandonment | null;
  options: VillageRiskPanel["options"];
  cost: VillageOutlook["cost"];
  trace: (VillageOutlook["trace"][number] & { expected: number | null })[];
  evidence: VillageOutlook["options"][number]["expectations"];
  excluded: Exclusion[];
}>;

/** Coordinator-retained, canonical state. The ledger itself is never passed to the planner. */
export type VillagePlanState = DeepReadonly<{
  formatVersion: 1;
  at: number;
  route: Route;
  status: "ACTIVE" | "ABANDONED" | "COMPLETED";
  holds: LedgerReservation[];
  completed: Success[];
  paid: number;
  lastAbandoned: Abandonment | null;
}>;

/** Inputs produced by MEN-02, PSI-02, PSI-04, PSI-05 and an optional prior closed attempt. */
export interface VillagePlanContext
  extends Omit<VillageOutcomeContext, "prior">, Pick<VillageRiskContext, "values" | "archive"> {
  readonly previous?: VillagePlanState;
}

/** The coordinator publishes state and ledger together, or neither. */
export interface VillagePlanUpdate {
  readonly state: VillagePlanState;
  readonly ledger: VillageLedger;
}

/** A reader scoped to the owner is required when reconsidering new evidence. */
export interface VillagePlanWorld extends VillagePlanUpdate {
  readonly claims: Pick<VillageClaimIndex, "read">;
}

/** No partial output escapes on malformed requests or stale coordinator input. */
export interface VillagePlanError {
  readonly code: "INVALID_PLAN" | "INVALID_VIEW" | "INVALID_WORLD" | "STALE_PLAN";
}
