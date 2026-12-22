/** Checked employment facts and the physical workshop request for one civil day. */
import { z } from "zod";

import type { Instant } from "./calendar.ts";
import { healthRegistry } from "./health-schema.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";
import { needsOpening } from "./needs-schema.ts";
import { workshopSchema } from "./production-schema.ts";
import type { AccountId } from "./transaction-types.ts";

/** Version of the employment book and pay-per-minute profile. */
export const PAYROLL_FORMAT_VERSION = 1;

function id<T extends number>() {
  return z.uint32().transform((n) => (n + 0) as T);
}

const fact = id<VillageFactId>();
const at = id<Instant>();
const unit = z.strictObject({
  id: z.uint32(),
  account: id<AccountId>(),
  place: id<VillagePlaceId>(),
});
const terms = { fact, at, unit: z.uint32(), worker: id<ResidentId>() };
const offer = z.discriminatedUnion("kind", [
  z.strictObject({ ...terms, kind: z.literal("PAID"), perMinute: z.uint32().min(1) }),
  z.strictObject({ ...terms, kind: z.literal("FAMILY"), perMinute: z.literal(0) }),
]);
const answer = z.strictObject({ fact, at, offer: fact, accepted: z.boolean() });
const departure = z.strictObject({
  fact,
  at,
  contract: fact,
  kind: z.enum(["DISMISSAL", "RESIGNATION"]),
});
const shift = z
  .strictObject({ work: fact, contract: fact, from: at, until: at, present: z.boolean() })
  .refine((row) => row.until > row.from);

export const payrollSchema = z.strictObject({
  formatVersion: z.literal(PAYROLL_FORMAT_VERSION),
  units: z.array(unit).min(1),
  workers: z.array(needsOpening.refine((row) => row.charges.length === 0)).min(1),
  offers: z.array(offer),
  replies: z.array(answer),
  exits: z.array(departure),
  shifts: z.array(shift),
  health: healthRegistry,
  workshop: workshopSchema,
});

/** External v1 document, before validated integers acquire their brands. */
export type PayrollRequest = z.input<typeof payrollSchema>;
export type PayrollPlan = z.output<typeof payrollSchema>;
export type Assignment = z.output<typeof shift>;
export type Unit = z.output<typeof unit>;
export type JobOffer = z.output<typeof offer>;
