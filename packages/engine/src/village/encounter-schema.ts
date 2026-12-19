/**
 * Versioned shapes of the external data an encounter accepts (ADR 0046,
 * LAR-03). The interleaved external events are fixed entries (A2) with stable
 * ids; they are validated as a whole before any state is touched.
 */
import { z } from "zod";

import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import { type EncounterError, type EncounterExternalEvent } from "./encounter-types.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";

function brandedId<T extends number>() {
  return z
    .int()
    .min(0)
    .transform((value) => (value + 0) as T);
}

const residentIdSchema = brandedId<ResidentId>();
const eventIdSchema = brandedId<VillageFactId>();
const instantSchema = z
  .int()
  .min(0)
  .transform((value) => (value + 0) as Instant);

const arrivalSchema = z.strictObject({
  kind: z.literal("ARRIVAL"),
  eventId: eventIdSchema,
  instant: instantSchema,
  resident: residentIdSchema,
});

const urgencySchema = z.strictObject({
  kind: z.literal("URGENCY"),
  eventId: eventIdSchema,
  instant: instantSchema,
});

const chargeSchema = z.strictObject({
  kind: z.literal("CHARGE"),
  eventId: eventIdSchema,
  instant: instantSchema,
  resident: residentIdSchema,
  amount: z.int().min(0),
});

/** Strict shape of one external event, discriminated by its kind. */
export const encounterExternalEventSchema: z.ZodType<EncounterExternalEvent> = z.discriminatedUnion(
  "kind",
  [arrivalSchema, urgencySchema, chargeSchema],
);

const externalEventsSchema = z.array(encounterExternalEventSchema);

function failure(path: string, message: string): EncounterError {
  return { code: "INVALID_EVENT", field: `${path}: ${message}` };
}

/**
 * Validates a list of external events from outside data. The result keeps the
 * order given; the encounter sorts and deduplicates them canonically.
 */
export function parseEncounterExternalEvents(
  raw: unknown,
): Result<readonly EncounterExternalEvent[], EncounterError> {
  const parsed = externalEventsSchema.safeParse(raw);
  if (!parsed.success) {
    const issue = parsed.error.issues[0];
    if (issue === undefined) {
      return err({ code: "INVALID_EVENT" });
    }
    return err(failure(issue.path.join(".") || "events", issue.message));
  }
  return ok(parsed.data);
}
