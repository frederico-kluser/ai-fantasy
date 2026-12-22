/** Public activity rules of the synthetic functional profile (VID-03, ADR 0056). */
import { err, ok } from "../domain/result.ts";
import { currentHealth } from "./health-read.ts";
import { readHealth, type HealthRegistry } from "./health-schema.ts";
import type { HealthResult, VillageHealth, VillageHealthError } from "./health-types.ts";
import { needsActivity, type NeedsActivity } from "./needs-schema.ts";
import { admitActivity } from "./needs-start.ts";
import type { NeedsRestriction, VillageNeedsState } from "./needs-types.ts";

export { healthSignalFor, projectVillageHealth } from "./health-read.ts";
export type { VillageHealthRequest, HealthEpisode } from "./health-schema.ts";
export type {
  CareAppointment,
  CareMinutes,
  FunctionalLimits,
  HabitHistory,
  HealthResult,
  HealthSignal,
  VillageHealth,
  VillageHealthError,
} from "./health-types.ts";

function refused(health: VillageHealth, action: NeedsActivity): VillageHealthError | null {
  if (action.activity === "WAIT") return null;
  const occupied = health.appointments.some(
    (row) => row.refusal === null && row.from <= health.at && health.at < row.until,
  );
  if (occupied) return { code: "CARE_COMMITMENT" };
  const { canWork, canSocialize, canSelfCare, assisted } = health.limits;
  if (action.activity === "WORK" && !canWork) return { code: "HEALTH_RESTRICTION" };
  if (action.activity === "LEISURE" && !canSocialize) return { code: "HEALTH_RESTRICTION" };
  if ("operationId" in action && !canSelfCare && !assisted) return { code: "CARE_REQUIRED" };
  return null;
}

function episodeStop(
  health: VillageHealth,
  book: HealthRegistry,
  action: NeedsActivity,
): NeedsRestriction | null {
  const future = book.episodes.find(
    (row) => row.resident === health.resident && row.from > health.at,
  );
  const affected = action.activity === "WORK" || action.activity === "LEISURE";
  if (!affected || future === undefined || future.from >= action.until) return null;
  return { at: future.from, reason: "HEALTH" };
}

function nextRestriction(
  health: VillageHealth,
  book: HealthRegistry,
  action: NeedsActivity,
): NeedsRestriction | null {
  if (action.activity === "WAIT") return null;
  let stop = episodeStop(health, book, action);
  for (const row of health.appointments) {
    const end = stop?.at ?? action.until;
    if (row.refusal === null && health.at < row.from && row.from < end) {
      stop = { at: row.from, reason: "CARE" };
    }
  }
  return stop;
}

function overlapsFact(action: NeedsActivity, book: HealthRegistry): boolean {
  if (action.activity === "WAIT") return false;
  const id = action.eventId;
  return (
    book.episodes.some((row) => row.fact === id) ||
    book.care.some((row) => row.fact === id || row.helperStay === id || row.dependentStay === id)
  );
}

/**
 * Admit a VID-02 action at the current instant with the functional restrictions
 * in force. Later interruptions reach the normal needs clock without exposing
 * the private cause or prepaying a shift.
 */
export function startVillageHealthActivity(
  state: VillageNeedsState,
  raw: unknown,
  request: unknown,
): HealthResult<VillageNeedsState> {
  if (state.active !== null) return err({ code: "BUSY" });
  const book = readHealth(state, raw);
  if (!book.ok) return book;
  const parsed = needsActivity.safeParse(request);
  if (!parsed.success) return err({ code: "INVALID_ACTIVITY" });
  const action = parsed.data;
  if (overlapsFact(action, book.value)) return err({ code: "DUPLICATE_FACT" });
  const health = currentHealth(state, book.value);
  if (!health.ok) return health;
  const denial = refused(health.value, action);
  if (denial !== null) return err(denial);
  const started = admitActivity(state, action, health.value.limits.assisted);
  if (!started.ok) return started;
  const active = started.value.active;
  const restriction = nextRestriction(health.value, book.value, action);
  if (restriction === null || active === null) return started;
  return ok({ ...started.value, active: { ...active, restriction } });
}
