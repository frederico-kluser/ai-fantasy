/** Current ability and restricted observations for VID-03. */
import { URGENT } from "../domain/constants.ts";
import { div } from "../domain/math.ts";
import { err, ok } from "../domain/result.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import { residentExists } from "./foundation-shared.ts";
import { appointmentsOf, countCare } from "./health-care.ts";
import { readHealth, type HealthRegistry } from "./health-schema.ts";
import type { HabitHistory, HealthResult, HealthSignal, VillageHealth } from "./health-types.ts";
import type { ResidentId } from "./ids.ts";
import { lifePositionOf } from "./life-state.ts";
import type {
  ActiveNeedsInterval,
  NeedsConsumption,
  NeedsRestriction,
  VillageNeedsState,
} from "./needs-types.ts";

function countUse(
  counts: { portions: number; drinks: number; washes: number },
  consumption: NeedsConsumption,
): void {
  if (consumption.need === "hunger") counts.portions += consumption.amount;
  if (consumption.need === "thirst") counts.drinks++;
  if (consumption.need === "hygiene") counts.washes++;
}

function habitsOf(state: VillageNeedsState): HabitHistory {
  const clock = state.life.instant;
  const start = div(clock, SECONDS_PER_DAY) * SECONDS_PER_DAY;
  const rows = state.active === null ? state.history : [...state.history, state.active];
  const habits = { restSeconds: 0, workSeconds: 0, portions: 0, drinks: 0, washes: 0 };
  for (const row of rows) {
    const seconds = Math.max(0, Math.min(clock, row.until) - Math.max(start, row.from));
    if (row.activity === "REST") habits.restSeconds += seconds;
    if (row.activity === "WORK") habits.workSeconds += seconds;
    if (row.from < start || row.consumption === null) continue;
    countUse(habits, row.consumption);
  }
  return habits;
}

/** Project already validated facts at the exact instant of the needs clock. */
export function currentHealth(
  state: VillageNeedsState,
  book: HealthRegistry,
): HealthResult<VillageHealth> {
  const { resident, levels, life } = state;
  const at = life.instant;
  const position = lifePositionOf(life, resident);
  if (position === null) return err({ code: "INVALID_LIFE" });
  const active = book.episodes.filter(
    (row) => row.resident === resident && row.from <= at && at < row.until,
  );
  const appointments = appointmentsOf(state, book);
  const care = countCare(state, position.care, active, appointments);
  const available = active.length === 0;
  const limits = {
    canWork: available && position.capabilities.work > 0 && levels.fatigue < URGENT,
    canSocialize: available && levels.hunger < URGENT,
    canSelfCare: available && position.care !== "FULL",
    assisted: care.required > 0 && care.missing === 0,
  };
  return ok({
    formatVersion: 1,
    profile: 1,
    at,
    resident,
    active,
    care,
    limits,
    appointments,
    habits: habitsOf(state),
  });
}

/** Authoritative functional state. Call healthSignalFor for a third party instead. */
export function projectVillageHealth(
  state: VillageNeedsState,
  raw: unknown,
): HealthResult<VillageHealth> {
  const book = readHealth(state, raw);
  return book.ok ? currentHealth(state, book.value) : book;
}

function attending(state: VillageNeedsState, observer: ResidentId): boolean {
  const at = state.life.instant;
  return state.visits.meetings.some(
    (row) =>
      row.from <= at &&
      at < row.until &&
      row.attention.includes(state.resident) &&
      row.attention.includes(observer),
  );
}

/** Only common attention at this instant exposes a symptom. No private record is spread. */
export function healthSignalFor(
  state: VillageNeedsState,
  raw: unknown,
  observer: number,
): HealthResult<HealthSignal | null> {
  if (
    !Number.isSafeInteger(observer) ||
    !residentExists(state.foundation, observer as ResidentId)
  ) {
    return err({ code: "UNKNOWN_RESIDENT" });
  }
  const health = projectVillageHealth(state, raw);
  if (!health.ok) return health;
  if (observer === state.resident || !attending(state, observer as ResidentId)) return ok(null);
  if (health.value.active.length === 0) return ok(null);
  return ok({ resident: state.resident, at: state.life.instant, signal: "REDUCED_ACTIVITY" });
}

function episodeStop(
  health: VillageHealth,
  book: HealthRegistry,
  action: ActiveNeedsInterval,
): NeedsRestriction | null {
  const future = book.episodes.find(
    (row) => row.resident === health.resident && row.from > health.at,
  );
  const affected = action.activity === "WORK" || action.activity === "LEISURE";
  if (!affected || future === undefined || future.from >= action.until) return null;
  return { at: future.from, reason: "HEALTH" };
}

function careStop(health: VillageHealth, active: ActiveNeedsInterval): NeedsRestriction | null {
  let until = active.until;
  for (const row of health.appointments) {
    if (row.refusal === null && health.at < row.from && row.from < until) until = row.from;
  }
  return until < active.until ? { at: until, reason: "CARE" } : null;
}

// Only commitments known at admission bound the stay seen by later requests.
// A private episode may stop work sooner, but cannot free time in advance.
export function scheduledInterval(
  health: VillageHealth,
  book: HealthRegistry,
  active: ActiveNeedsInterval,
): ActiveNeedsInterval {
  if (active.stay === null) return active;
  const episode = episodeStop(health, book, active);
  const care = careStop(health, active);
  if (care === null) return episode === null ? active : { ...active, restriction: episode };
  const stay = care.at < active.stay.until ? { ...active.stay, until: care.at } : active.stay;
  const restriction = episode !== null && episode.at <= care.at ? episode : care;
  return { ...active, stay, restriction };
}
