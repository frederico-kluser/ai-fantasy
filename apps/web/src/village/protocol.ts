/** The worker exchanges commands and public observations, never an editable world. */
import {
  calendarSetSchema,
  HORIZON_SECONDS,
  SECONDS_PER_DAY,
  type CalendarSet,
} from "@ai-fantasy/engine";
import { z } from "zod";
import { dayLabel } from "./clock.ts";

export const digest = z.string().regex(/^[a-f0-9]{16}$/);
export const campaignId = z.uint32().min(1);
export const setupSchema = z.strictObject({
  population: z.int().min(100).max(300),
  seed: z.uint32(),
  parents: z.union([z.literal(1), z.literal(2)]),
  capacity: z.int().min(1).max(300),
});
const revision = z.int().min(1);
const base = { campaign: campaignId };
const commandSchema = z.discriminatedUnion("kind", [
  z.strictObject({ ...base, kind: z.literal("CREATE"), config: setupSchema }),
  z.strictObject({ ...base, kind: z.literal("OPEN") }),
  z.strictObject({ ...base, kind: z.literal("ADVANCE"), revision, date: z.string().max(24) }),
  z.strictObject({ ...base, kind: z.literal("RESUME"), revision }),
]);
export const requestSchema = z.strictObject({
  v: z.literal(1),
  id: z.int().min(1),
  command: commandSchema,
});

const personSchema = z.strictObject({
  resident: z.uint32(),
  nameId: z.int().min(0).max(15),
  age: z.uint32(),
  stage: z.enum(["INFANT", "CHILD", "ADOLESCENT", "ADULT", "ELDER"]),
});
const label = z.string().regex(/^\d{2}\/\d{2}\/\d{4}$/);
const instant = z.int().min(0).max(HORIZON_SECONDS).multipleOf(SECONDS_PER_DAY);
export const clockSchema = z
  .strictObject({ at: instant, from: instant, target: instant })
  .refine((row) => row.from <= row.at && row.at <= row.target);
const viewSchema = z
  .strictObject({
    ...base,
    revision,
    config: setupSchema,
    block: digest,
    hash: digest,
    ...clockSchema.shape,
    calendar: calendarSetSchema.transform((value): CalendarSet => value),
    date: label,
    targetDate: label,
    homes: z.uint32(),
    workers: z.uint32(),
    workshops: z.uint32(),
    personDays: z.int().min(0),
    people: z.array(personSchema).min(100).max(300),
  })
  .refine(
    (view) => clockSchema.safeParse({ at: view.at, from: view.from, target: view.target }).success,
  )
  .refine(
    (view) =>
      view.date === dayLabel(view.calendar, view.at) &&
      view.targetDate === dayLabel(view.calendar, view.target),
  )
  .refine(
    (view) =>
      view.people.length === view.config.population &&
      view.people.every((p, i) => p.resident === i),
  );

const issue = z.enum([
  "PROTOCOL",
  "WORKER",
  "CONFIG",
  "CAPACITY",
  "DATE",
  "CONFLICT",
  "OFFLINE",
  "NOT_FOUND",
  "DAMAGED",
]);
const envelope = { v: z.literal(1), id: z.int().min(0) };
export const replySchema = z.discriminatedUnion("ok", [
  z.strictObject({ ...envelope, ok: z.literal(true), view: viewSchema }),
  z.strictObject({ ...envelope, ok: z.literal(false), error: issue }),
]);

export type VillageSetup = z.infer<typeof setupSchema>;
export type VillageCommand = z.infer<typeof commandSchema>;
export type VillageIssue = z.infer<typeof issue>;
export type VillageClock = z.infer<typeof clockSchema>;
export type VillageView = z.infer<typeof viewSchema>;
export type VillageReply = z.infer<typeof replySchema>;
