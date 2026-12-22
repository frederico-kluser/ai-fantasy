/** Wire format for one private agenda (MEN-02, ADR 0072). */
import { z } from "zod";
import type { VillageLeisure } from "./leisure.ts";
import type { VillageMaterialGoals } from "./material-goals.ts";
import type { VillageNeedsState, VillageNeed } from "./needs-types.ts";
import type { VillageReflectionState } from "./reflections.ts";

const id = z.uint32().positive();
const at = z.uint32();
const points = z.uint32().max(10000);
const cause = id;
const decision = { id, at, cause };
const project = z.strictObject({
  ...decision,
  motive: z.enum(["VOCATION", "STUDY", "COMMITMENT", "PARTNER_CARE"]),
  importance: points,
  deadline: at,
  delayPerHour: points,
  topic: id.max(16_777_215).optional(),
  partner: z.uint32().optional(),
});
const change = z.discriminatedUnion("kind", [
  z.strictObject({ ...decision, kind: z.literal("SUSPEND"), blockedBy: id.nullable() }),
  z.strictObject({ ...decision, kind: z.literal("REPLACE"), successor: id }),
  z.strictObject({ ...decision, kind: z.enum(["RESUME", "ABANDON", "COMPLETE"]) }),
]);
const offer = z.strictObject({
  at,
  id,
  goals: z.array(id).min(1).max(4096),
  seconds: id,
  money: z.uint32(),
});
const reservation = z.strictObject({
  id: z.uint32(),
  at,
  source: z.enum(["TASK", "MATERIAL", "LEISURE"]),
});
export const goalSchema = z.strictObject({
  formatVersion: z.literal(1),
  resident: z.uint32(),
  projects: z.array(project).max(4096),
  changes: z.array(change).max(4096),
  offers: z.array(offer).max(4096),
  reservations: z.array(reservation).max(4096),
});
export type Project = z.output<typeof project>;
export type Change = z.output<typeof change>;
export type Offer = z.output<typeof offer>;
export type Booking = z.output<typeof reservation>;
export type Request = z.output<typeof goalSchema>;

/** Personal decisions, offers and bookings. Durations are in simulated seconds. */
export type VillageGoalRequest = z.input<typeof goalSchema>;

/** Trusted engine projections of the same resident at a review, before booking. */
export interface VillageGoalFrame {
  readonly body: VillageNeedsState;
  readonly leisure: VillageLeisure;
  readonly material: VillageMaterialGoals;
  readonly reflections: VillageReflectionState;
}

/** Reconstruct the agenda from personal reviews and news received by the cut. */
export interface VillageGoalContext {
  readonly archive: unknown;
  readonly frames: readonly VillageGoalFrame[];
}

/** Refusals never identify another resident's hidden claim or agenda. */
export interface VillageGoalError {
  readonly code: "INVALID_GOALS" | "INVALID_CONTEXT" | "INVALID_RESERVATION";
}

export interface Reservation {
  source: Booking["source"];
  id: number;
  from: number;
  until: number;
  money: number;
  goals: readonly number[];
}

interface End {
  at: number;
  cause: number;
  reason: "ABANDON" | "COMPLETE" | "REPLACE" | "BEREAVEMENT" | "DEADLINE";
  successor: number | null;
}

export interface Current extends Project {
  pause: { at: number; cause: number; blockedBy: number | null } | null;
  end: End | null;
}

interface Transition {
  id: number;
  at: number;
  cause: number;
  reason: "START" | "RESUME" | "SUSPEND" | End["reason"];
  related: number | null;
}

export interface Diary {
  projects: Map<number, Current>;
  history: Transition[];
  reservations: Reservation[];
}

export interface Candidate {
  source: Booking["source"] | "WAIT" | "NEED";
  id: number;
  goals: readonly number[];
  need: VillageNeed | null;
  seconds: number;
  money: number;
  priority: number;
  reason: string | null;
}
