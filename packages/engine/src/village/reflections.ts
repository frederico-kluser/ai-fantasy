/** A private resident scheduler over PSI-02, PSI-03 and VID-02 (ADR 0064). */
import { err, ok } from "../domain/result.ts";
import { hashState } from "../session/hash.ts";
import { advanceVillageEmotions } from "./emotions.ts";
import { advanceVillageNeeds } from "./needs.ts";
import {
  openingSchema,
  savedSchema,
  type Clock,
  type ReflectionResult,
  type VillageReflectionContext,
  type VillageReflectionState,
  type VillageReflectionStep,
} from "./reflection-schema.ts";
import { settle } from "./reflection-events.ts";
import { elapsed } from "./reflection-time.ts";
import { consistent } from "./reflection-check.ts";
import { openTopics } from "./reflection-topic.ts";
import { TRANSACTION_INT_MAX } from "./transaction-types.ts";

export type {
  VillageReflectionContext,
  VillageReflectionError,
  VillageReflectionState,
  VillageReflectionStep,
} from "./reflection-schema.ts";

function sealed(clock: Clock): VillageReflectionState {
  return { ...clock, digest: hashState(clock) };
}

function aligned(context: VillageReflectionContext) {
  const { body, emotions } = context;
  return emotions.at === body.life.instant && advanceVillageEmotions(emotions, body).ok;
}

/** Validate a profile and schedule only issues with private evidence at the current instant. */
export function createVillageReflections(
  context: VillageReflectionContext,
  raw: unknown,
): ReflectionResult<VillageReflectionState> {
  const parsed = openingSchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_REFLECTION" });
  if (!aligned(context)) return err({ code: "INVALID_CALENDAR" });
  const clock = openTopics(parsed.data, context);
  if (!clock.ok) return clock;
  const initial = settle(clock.value, context);
  return initial ? ok(sealed(initial)) : err({ code: "INVALID_DRAW" });
}

function restored(
  saved: unknown,
  context: VillageReflectionContext,
  target: number,
): ReflectionResult<Clock> {
  const parsed = savedSchema.safeParse(saved);
  if (!parsed.success) return err({ code: "INVALID_REFLECTION" });
  const { digest, ...clock } = parsed.data;
  if (hashState(clock) !== digest) return err({ code: "INVALID_REFLECTION" });
  if (
    !aligned(context) ||
    clock.at !== context.body.life.instant ||
    clock.resident !== context.body.resident
  )
    return err({ code: "INVALID_CALENDAR" });
  if (!consistent(clock, context)) return err({ code: "INVALID_REFLECTION" });
  if (!validTarget(clock, target)) return err({ code: "INVALID_CALENDAR" });
  return ok(clock);
}

function validTarget(clock: Clock, target: number) {
  return Number.isSafeInteger(target) && target >= clock.at && target <= TRANSACTION_INT_MAX;
}

function step(
  context: VillageReflectionContext,
  target: number,
): ReflectionResult<VillageReflectionContext> {
  const body = advanceVillageNeeds(context.body, target);
  if (!body.ok || body.value.life.instant <= context.body.life.instant)
    return err({ code: "INVALID_CALENDAR" });
  const emotions = advanceVillageEmotions(context.emotions, body.value);
  if (!emotions.ok) return err({ code: "INVALID_CALENDAR" });
  return ok({ body: body.value, emotions: emotions.value, claims: context.claims });
}

/** Reopen a personal clock and advance the three projections to the next stop or target. */
export function advanceVillageReflections(
  saved: unknown,
  context: VillageReflectionContext,
  target: number,
): ReflectionResult<VillageReflectionStep> {
  const prior = restored(saved, context, target);
  if (!prior.ok) return prior;
  let current = context;
  let clock = settle(prior.value, current);
  while (clock && clock.at < target && current.body.active) {
    const cut = Math.min(target, clock.nextAt ?? target, current.body.active.until);
    const moved = step(current, cut);
    if (!moved.ok) return moved;
    const next = elapsed(clock, current.body, moved.value.body.life.instant);
    current = moved.value;
    clock = settle(next, current);
  }
  if (!clock) return err({ code: "INVALID_DRAW" });
  return ok({ state: sealed(clock), body: current.body, emotions: current.emotions });
}
