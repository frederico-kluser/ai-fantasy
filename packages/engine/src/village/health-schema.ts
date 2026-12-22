/** Strict functional episodes and local care commitments (VID-03, ADR 0056). */
import { z } from "zod";

import { div } from "../domain/math.ts";
import { err, ok } from "../domain/result.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import { placeExists, residentExists } from "./foundation-shared.ts";
import type { HealthResult } from "./health-types.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";
import type { VillageNeedsState } from "./needs-types.ts";

function id<T extends number>() {
  return z.uint32().transform((n) => (n + 0) as T);
}

const fact = id<VillageFactId>();
const resident = id<ResidentId>();
const at = id<Instant>();
const interval = { from: at, until: at };

/** Functional episode shared by the activity and life-course clocks. */
export const healthEpisodeSchema = z
  .strictObject({
    ...interval,
    fact,
    resident,
    cause: z.enum(["INJURY", "ILLNESS", "INCAPACITY"]),
  })
  .refine((row) => row.from < row.until);

const attendance = z.strictObject(interval).refine((row) => row.from < row.until);
const care = z
  .strictObject({
    ...interval,
    fact,
    bookedAt: at,
    helper: resident,
    dependent: resident,
    helperStay: fact,
    dependentStay: fact,
    place: id<VillagePlaceId>(),
    accepted: z.boolean(),
    received: attendance.nullable(),
  })
  .refine((row) => row.helper !== row.dependent)
  .refine((row) => row.bookedAt <= row.from && row.from < row.until)
  .refine((row) => (row.until - row.from) % 60 === 0)
  .refine((row) => div(row.from, SECONDS_PER_DAY) === div(row.until - 1, SECONDS_PER_DAY))
  .refine(
    (row) =>
      row.received === null || (row.from <= row.received.from && row.received.until <= row.until),
  );

export const healthRegistry = z.strictObject({
  formatVersion: z.literal(1),
  episodes: z.array(healthEpisodeSchema),
  care: z.array(care),
});

/** Stable ids on a validated functional record. */
export type HealthEpisode = z.output<typeof healthEpisodeSchema>;
export type CareBooking = z.output<typeof care>;
export type HealthRegistry = z.output<typeof healthRegistry>;
export type VillageHealthRequest = z.input<typeof healthRegistry>;

function factsUsed(state: VillageNeedsState): Set<VillageFactId> {
  const { residents, households, places } = state.foundation.identities;
  const { stays, moves, meetings } = state.visits;
  const facts = new Set<VillageFactId>([
    ...[...residents, ...households, ...places].map((row) => row.createdBy),
    ...[...stays, ...moves, ...meetings].map((row) => row.eventId),
  ]);
  const active = state.active?.eventId;
  if (active !== null && active !== undefined) facts.add(active);
  return facts;
}

function freshFacts(state: VillageNeedsState, book: HealthRegistry): boolean {
  const prior = factsUsed(state);
  const ids = [
    ...book.episodes.map((row) => row.fact),
    ...book.care.flatMap((row) => [row.fact, row.helperStay, row.dependentStay]),
  ];
  return ids.every((value) => !prior.has(value)) && new Set(ids).size === ids.length;
}

/** Validate every reference before sorting a private copy of the journal. */
export function readHealth(state: VillageNeedsState, raw: unknown): HealthResult<HealthRegistry> {
  const parsed = healthRegistry.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_HEALTH" });
  const book = parsed.data;
  const known = (person: ResidentId) => residentExists(state.foundation, person);
  if (!book.episodes.every((row) => known(row.resident))) return err({ code: "UNKNOWN_RESIDENT" });
  if (!book.care.every((row) => known(row.helper) && known(row.dependent))) {
    return err({ code: "UNKNOWN_RESIDENT" });
  }
  if (!book.care.every((row) => placeExists(state.foundation, row.place))) {
    return err({ code: "UNKNOWN_PLACE" });
  }
  if (!freshFacts(state, book)) return err({ code: "DUPLICATE_FACT" });
  book.episodes.sort((a, b) => a.from - b.from || a.fact - b.fact);
  book.care.sort((a, b) => a.bookedAt - b.bookedAt || a.fact - b.fact);
  return ok(book);
}
