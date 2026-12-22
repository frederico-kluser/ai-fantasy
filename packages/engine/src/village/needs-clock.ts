/** The four exact TEM-05 clocks for the synthetic household profile. */
import { URGENT } from "../domain/constants.ts";
import { itemAt } from "../domain/lookup.ts";
import { BP_SCALE } from "../domain/math.ts";
import { err, ok } from "../domain/result.ts";
import { integrateCounters, nextThresholdWake } from "./advance-counters.ts";
import type { PassiveCounter, PassiveCounterId } from "./advance-types.ts";
import type { Instant } from "./calendar.ts";
import { advanceLife } from "./life-state.ts";
import {
  NEED_IDS,
  type NeedValues,
  type NeedsResult,
  type NeedsWake,
  type VillageNeedsState,
} from "./needs-types.ts";

// Scenario hypotheses in village-needs.md, in deficit points per simulated hour.
const HOURLY = { fatigue: 300, hunger: 250, thirst: 360, hygiene: 125 } as const;
const SLEEP = -900;
const SCALE = 3600;

function counters(state: VillageNeedsState): readonly PassiveCounter[] {
  const sleeping = state.active?.activity === "REST";
  return NEED_IDS.map((need, index) => ({
    id: index as PassiveCounterId,
    level: state.levels[need],
    remainder: state.remainders[need],
    rate: need === "fatigue" && sleeping ? SLEEP : HOURLY[need],
    scale: SCALE,
    min: 0,
    max: BP_SCALE,
    thresholds: [{ level: URGENT, direction: "RISE" }],
  }));
}

function amounts(rows: readonly PassiveCounter[], key: "level" | "remainder"): NeedValues {
  // The same ordered tuple created all four counters. TEM-05 keeps that order.
  return {
    fatigue: itemAt(rows, 0)[key],
    hunger: itemAt(rows, 1)[key],
    thirst: itemAt(rows, 2)[key],
    hygiene: itemAt(rows, 3)[key],
  };
}

function plannedEnd(active: NonNullable<VillageNeedsState["active"]>): Instant {
  const end = active.until;
  return Math.min(end, active.restriction?.at ?? end, active.alarm ?? end) as Instant;
}

/** Recompute after every change of activity or consumption. No stale wake survives relief. */
export function nextNeedsWake(state: VillageNeedsState): NeedsWake | null {
  const active = state.active;
  if (active === null) return null;
  const rise = nextThresholdWake(counters(state), state.life.instant);
  const charge = state.charges[0]?.at;
  const end = plannedEnd(active);
  const at = Math.min(end, rise?.instant ?? end, charge ?? end) as Instant;
  return {
    at,
    urgent: rise?.instant === at ? rise.counterIds.map((id) => itemAt(NEED_IDS, id)) : [],
    alarm: active.alarm === at,
    completed: active.until === at,
    ...(active.restriction?.at === at ? { restriction: active.restriction.reason } : {}),
    charge: charge === at,
  };
}

/** Move only up to a known cut or wake, carrying both parts of every balance. */
export function stepNeeds(state: VillageNeedsState, to: Instant): NeedsResult<VillageNeedsState> {
  const elapsed = to - state.life.instant;
  const movement = integrateCounters(counters(state), elapsed, to);
  if (!movement.ok) return err({ code: "INVALID_COUNTER" });
  const life = advanceLife(state.life, to);
  if (!life.ok) return err({ code: "INVALID_LIFE" });
  return ok({
    ...state,
    life: life.value,
    levels: amounts(movement.value.counters, "level"),
    remainders: amounts(movement.value.counters, "remainder"),
  });
}
