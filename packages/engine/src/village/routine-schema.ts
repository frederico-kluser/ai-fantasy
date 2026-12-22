/** Strict external requests for LAR-06. All ids use the TEM-04 integer profile. */
import { z } from "zod";

import { BP_SCALE, div } from "../domain/math.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";
import type { TransferOrder } from "./ledger-types.ts";
import {
  TRANSACTION_INT_MAX,
  type AccountId,
  type OperationId,
  type ResourceId,
} from "./transaction-types.ts";

const u32 = z.int().min(0).max(TRANSACTION_INT_MAX);
const preference = z.int().min(0).max(BP_SCALE);

// Branding follows validation, with negative zero normalized on import.
function identifier<T extends number>() {
  return u32.transform((n) => (n + 0) as T);
}

const instant = identifier<Instant>();
const resident = identifier<ResidentId>();
const account = identifier<AccountId>();
const operation = identifier<OperationId>();
const fact = identifier<VillageFactId>();
const resource = identifier<ResourceId>();

const payment = z.strictObject({
  counterparty: account,
  operationId: operation,
  amount: u32.min(1),
  at: instant.optional(),
});

const deferred = z.strictObject({
  eventId: fact,
  at: instant,
  order: z.strictObject({
    kind: z.literal("TRANSFER"),
    operationId: operation,
    from: account,
    to: account,
    resource,
    amount: u32.min(1),
  }),
});

/** A settlement carried across midnight with the fact that earned or incurred it. */
export interface RoutinePending {
  readonly eventId: VillageFactId;
  readonly at: Instant;
  readonly order: TransferOrder;
}
/** Shape for imported midnight transfers. The opening agenda supplies their provenance. */
export const pendingSchema = z.array(deferred);

const companion = z.strictObject({
  resident,
  accepted: z.boolean(),
  meeting: fact,
});

const offer = z
  .strictObject({
    eventId: fact,
    place: identifier<VillagePlaceId>(),
    from: instant,
    until: instant,
    preference,
    activity: z.enum(["WORK", "REST", "MEAL", "LEISURE"]),
    payment: payment.optional(),
    companion: companion.optional(),
  })
  .refine((row) => row.until > row.from)
  .refine((row) => row.activity === "LEISURE" || row.companion === undefined)
  .refine((row) => row.activity === "WORK" || row.payment?.at === undefined)
  .refine((row) => row.activity !== "WORK" || row.payment !== undefined)
  .refine((row) => row.activity !== "REST" || row.payment === undefined);

/** One offer from a validated daily request. */
export type RoutineOffer = z.output<typeof offer>;

function withinDay(row: RoutineOffer, start: number): boolean {
  const at = row.payment?.at ?? row.until;
  return row.from >= start && at >= row.until && at <= start + SECONDS_PER_DAY;
}

/** All intervals and their settlements belong to this one civil day. */
export const routineDaySchema = z
  .strictObject({
    formatVersion: z.literal(1),
    day: z
      .int()
      .min(0)
      .max(div(TRANSACTION_INT_MAX, SECONDS_PER_DAY) - 1),
    resident,
    account,
    currency: resource,
    fatigue: preference,
    hunger: preference,
    leisureCooldown: u32,
    offers: z.array(offer),
  })
  .refine((day) => day.offers.every((row) => withinDay(row, day.day * SECONDS_PER_DAY)));

/** A single resident's complete day at the ingress boundary. */
export type RoutineDayRequest = z.input<typeof routineDaySchema>;
/** A validated daily request, with branded ids. */
export type RoutineDay = z.output<typeof routineDaySchema>;

const claim = z.strictObject({
  holder: account,
  operationId: operation,
  urgency: u32,
  deadline: instant.nullable(),
  known: z.boolean(),
  consented: z.boolean(),
  allowed: z.boolean(),
  used: z.boolean(),
});

const slot = z
  .strictObject({ from: instant, until: instant, claims: z.array(claim) })
  .refine((row) => row.until > row.from)
  .refine((row) => new Set(row.claims.map((bid) => bid.holder)).size === row.claims.length);

/** A bid for one exclusive block. */
export type RoutineClaim = z.output<typeof claim>;
/** One interval and the claims against it. */
export type RoutineSlot = z.output<typeof slot>;

function orderedSlots(slots: readonly RoutineSlot[]): boolean {
  const seen = new Set<OperationId>();
  let nextStart = 0;
  for (const row of slots) {
    if (row.from < nextStart) return false;
    nextStart = row.until;
    for (const bid of row.claims) {
      if (seen.has(bid.operationId)) return false;
      seen.add(bid.operationId);
    }
  }
  return true;
}

/** One exclusive resource, its draw key and an ordered set of blocks. */
export const routineQueueSchema = z.strictObject({
  formatVersion: z.literal(1),
  drawKey: z.strictObject({ low: u32, high: u32 }),
  resource,
  slots: z.array(slot).min(1).refine(orderedSlots),
});

/** The input document for replaying a facility's requests. */
export type RoutineQueueRequest = z.input<typeof routineQueueSchema>;
