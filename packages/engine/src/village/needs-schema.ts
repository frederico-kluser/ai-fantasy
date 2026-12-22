/** Strict ingress of the household needs profile (VID-02, ADR 0053). */
import { z } from "zod";

import { BP_SCALE } from "../domain/math.ts";
import type { Instant } from "./calendar.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";
import type { ObligationId } from "./ledger-types.ts";
import {
  TRANSACTION_INT_MAX,
  type AccountId,
  type OperationId,
  type ResourceId,
} from "./transaction-types.ts";

const unit = z.int().min(0).max(TRANSACTION_INT_MAX);
const level = z
  .int()
  .min(0)
  .max(BP_SCALE)
  .transform((n) => n + 0);

// Attach an internal id only after checking its integer domain.
function identifier<T extends number>() {
  return unit.transform((n) => (n + 0) as T);
}

const operationId = identifier<OperationId>();
const account = identifier<AccountId>();
const resource = identifier<ResourceId>();
const until = identifier<Instant>();
const charge = z.strictObject({
  at: until,
  operationId,
  obligation: identifier<ObligationId>(),
  amount: unit.min(1),
});

/** One resident's starting deficits and scheduled calls on the household book. */
export const needsOpening = z.strictObject({
  formatVersion: z.literal(1),
  resident: identifier<ResidentId>(),
  account,
  currency: resource,
  food: resource,
  water: resource,
  levels: z.strictObject({ fatigue: level, hunger: level, thirst: level, hygiene: level }),
  charges: z.array(charge),
});

const stay = { eventId: identifier<VillageFactId>(), place: identifier<VillagePlaceId>(), until };
const payment = z.strictObject({ operationId, counterparty: account, amount: unit.min(1) });
const preference = level.default(BP_SCALE);

/** An activity starts at the closed instant of the current life state. */
export const needsActivity = z.discriminatedUnion("activity", [
  z.strictObject({ activity: z.literal("WAIT"), until }),
  z.strictObject({ ...stay, activity: z.literal("REST"), preference, lead: unit }),
  z.strictObject({ ...stay, activity: z.literal("WORK"), preference, payment }),
  z.strictObject({ ...stay, activity: z.literal("LEISURE"), preference }),
  z.strictObject({
    ...stay,
    activity: z.literal("MEAL"),
    preference,
    operationId,
    portions: unit.min(1).max(2),
  }),
  z.strictObject({ ...stay, activity: z.literal("DRINK"), operationId }),
  z.strictObject({ ...stay, activity: z.literal("WASH"), operationId }),
]);

/** External profile and action documents, before ids receive their brands. */
export type NeedsOpeningRequest = z.input<typeof needsOpening>;
export type NeedsActivityRequest = z.input<typeof needsActivity>;
export type NeedsOpening = z.output<typeof needsOpening>;
export type NeedsActivity = z.output<typeof needsActivity>;
export type NeedsCharge = z.output<typeof charge>;
