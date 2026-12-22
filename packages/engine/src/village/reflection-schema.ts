/** Private episode clock, entry point and strict reload formats (ADR 0064). */
import { z } from "zod";

import type { Result } from "../domain/result.ts";
import type { DeepReadonly } from "../presets/primitives.ts";
import { drawKeySchema, drawReceiptSchema } from "./checkpoint-state-schema.ts";
import type { VillageClaimIndex } from "./claims.ts";
import type { VillageEmotionState } from "./emotions.ts";
import type { VillageNeedsState } from "./needs.ts";

const proposition = z.int().min(1).max(16_777_215);
const points = z.int().min(0).max(10_000);
const motive = z.enum(["REGRET", "RUMOR", "CONCERN"]);
const topic = z.strictObject({ proposition, motive, salience: points, pending: z.boolean() });
const change = z.strictObject({
  at: z.uint32(),
  kind: z.enum(["CHOOSE", "REFRESH", "RESOLVE"]),
  proposition,
});
const profile = {
  formatVersion: z.literal(1),
  style: z.enum(["DAMPED", "RUMINATIVE"]),
  key: drawKeySchema,
  changes: z.array(change),
};

export const openingSchema = z.strictObject({ ...profile, topics: z.array(topic).min(1) });
const trigger = z.enum(["SPONTANEOUS", "CHOSEN"]);
const during = z.enum(["WAIT", "WORK", "REST", "LEISURE", "MEAL", "DRINK", "WASH", "IDLE"]);
const due = z.strictObject({ at: z.uint32(), trigger, during });
const hypothesis = z.int().min(0).nullable();
const digest = z.string().regex(/^[a-f0-9]{16}$/);
const track = topic.extend({
  sustained: z.boolean(),
  available: z.boolean(),
  basis: digest,
  hypothesis,
  repeats: z.uint32(),
  remaining: z.uint32(),
  rate: z.uint32(),
  receipt: drawReceiptSchema,
  due: due.nullable(),
});
const event = z.strictObject({
  basis: digest,
  proposition,
  motive,
  trigger,
  during,
  dueAt: z.uint32(),
  from: z.uint32(),
  until: z.uint32(),
  sourceCount: z.int().min(1),
  hypothesis,
  outcome: z.enum(["UNCHANGED", "RECONSIDERED"]),
  receipt: drawReceiptSchema,
});

export const savedSchema = z.strictObject({
  openedAt: z.uint32(),
  ...profile,
  at: z.uint32(),
  resident: z.uint32(),
  pressure: points,
  tracks: z.array(track).min(1),
  active: event.nullable(),
  events: z.array(event),
  spent: z.uint32(),
  nextAt: z.uint32().nullable(),
  digest,
});

export type Opening = DeepReadonly<z.output<typeof openingSchema>>;
export type Track = DeepReadonly<z.output<typeof track>>;
export type Change = DeepReadonly<z.output<typeof change>>;
export type Episode = DeepReadonly<z.output<typeof event>>;
export type Clock = Omit<VillageReflectionState, "digest">;

/** One personal clock. No archive diagnostics, author labels or other residents' votes. */
export type VillageReflectionState = DeepReadonly<z.output<typeof savedSchema>>;

/** Trusted VID-02 and PSI-03 projections plus a read-only PSI-02 capability. */
export interface VillageReflectionContext {
  readonly body: VillageNeedsState;
  readonly emotions: VillageEmotionState;
  readonly claims: Pick<VillageClaimIndex, "read">;
}

/** The three projections at one closed instant. The claim reader is never serialized. */
export interface VillageReflectionStep extends Pick<VillageReflectionContext, "body" | "emotions"> {
  readonly state: VillageReflectionState;
}

/** Invalid personal clocks never publish a partial transition or another person's cause. */
export interface VillageReflectionError {
  readonly code: "INVALID_REFLECTION" | "INVALID_CALENDAR" | "NO_PRIVATE_EVIDENCE" | "INVALID_DRAW";
}

export type ReflectionResult<T> = Result<T, VillageReflectionError>;
