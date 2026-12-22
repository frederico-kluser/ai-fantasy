/** Strict opening and compact replay inputs for VID-05. */
import { z } from "zod";
import type { DeepReadonly } from "../presets/primitives.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";

/** Two fictional stages of the same length, independent of observed human rates. */
export const BIRTH_STAGE = 120 * SECONDS_PER_DAY;
export const BIRTH_TERM = 2 * BIRTH_STAGE;

function key<T extends number>() {
  return z.uint32().transform((id) => (id + 0) as T);
}

const person = key<ResidentId>();
const people = z
  .array(person)
  .refine((rows) => new Set(rows).size === rows.length)
  .transform((rows) => rows.sort((a, b) => a - b));
const event = { fact: key<VillageFactId>(), at: key<Instant>() };
const base = {
  ...event,
  carrier: person,
  parents: people.refine((rows) => rows.length <= 2),
  caregivers: people,
  context: z.enum(["STEADY", "STRAINED"]),
};

const opportunity = z
  .discriminatedUnion("mode", [
    z.strictObject({ ...base, mode: z.literal("NATURAL") }),
    z.strictObject({
      ...base,
      mode: z.literal("DIRECTED"),
      outcome: z.enum(["BIRTH", "NO_BIRTH"]),
    }),
  ])
  .refine((row) => row.fact <= 16_777_215 && row.at <= 4_294_967_295 - BIRTH_TERM);

const movement = z.strictObject({
  ...event,
  resident: person,
  dependents: people,
  to: key<VillagePlaceId>(),
});
const loss = z.strictObject({ ...event, resident: person });

function order<T extends { at: number; fact: number }>(rows: T[]): T[] {
  return rows.sort((a, b) => a.at - b.at || a.fact - b.fact);
}

export const birthLossesSchema = z.array(loss).transform(order);

export const birthPlanSchema = z.strictObject({
  formatVersion: z.literal(1),
  opportunities: z.array(opportunity).transform(order),
  moves: z.array(movement).transform(order),
  losses: birthLossesSchema,
});

export const birthSaveSchema = z.strictObject({
  formatVersion: z.literal(1),
  profile: z.literal(1),
  at: key<Instant>(),
  plan: birthPlanSchema,
  hash: z.string().regex(/^[0-9a-f]{16}$/),
});

/** Decoded stable plan. Each event's numeric references are checked against the opening. */
export type VillageBirthPlan = DeepReadonly<z.output<typeof birthPlanSchema>>;
export type BirthOpportunity = VillageBirthPlan["opportunities"][number];
export type BirthMove = VillageBirthPlan["moves"][number];
export type BirthLoss = VillageBirthPlan["losses"][number];
/** A closed checkpoint needs the same opening revision to restore. */
export type VillageBirthCheckpoint = DeepReadonly<z.output<typeof birthSaveSchema>>;
