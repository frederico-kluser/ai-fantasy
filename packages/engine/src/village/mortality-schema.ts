/** Authoritative inputs for one person's exposure starting at a committed opening. */
import { z } from "zod";
import type { Instant } from "./calendar.ts";
import { healthEpisodeSchema } from "./health-schema.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";
import { pendingSchema } from "./routine-schema.ts";

/** Version of the exposure, competing causes and settlement contract. */
export const MORTALITY_FORMAT_VERSION = 1;

function id<T extends number>() {
  return z.uint32().transform((n) => (n + 0) as T);
}
const at = id<Instant>();
const person = id<ResidentId>();
const fact = id<VillageFactId>();
const shock = z.strictObject({ fact, at, cause: z.enum(["ACCIDENT", "DISASTER"]) });
const activity = z
  .strictObject({
    eventId: fact,
    from: at,
    until: at,
    kind: z.enum(["WORK", "VISIT", "CARE", "OFFER"]),
  })
  .refine((row) => row.from < row.until);
const message = z.strictObject({ source: person, recipient: person, at });

export const mortalitySchema = z.strictObject({
  formatVersion: z.literal(MORTALITY_FORMAT_VERSION),
  resident: person,
  fact,
  key: z.strictObject({ low: z.uint32(), high: z.uint32() }),
  episodes: z.array(healthEpisodeSchema),
  shocks: z.array(shock),
  witnesses: z.array(person),
  messages: z.array(message),
  activities: z.array(activity),
  payments: pendingSchema,
});

export type Plan = z.output<typeof mortalitySchema>;
export type MortalityRequest = z.input<typeof mortalitySchema>;
