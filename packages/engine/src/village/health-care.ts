/** Household care appointments share the actual LAR-02 agenda (ADR 0056). */
import { div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import type { CareBooking, HealthEpisode, HealthRegistry } from "./health-schema.ts";
import type { CareAppointment, CareMinutes } from "./health-types.ts";
import { lifePositionOf } from "./life-state.ts";
import type { CareDependency } from "./life-types.ts";
import type { VillageNeedsState } from "./needs-types.ts";
import { sortVisits } from "./visits-common.ts";
import { planStay } from "./visits-plan.ts";
import type { VillageVisits } from "./visits-types.ts";

type Refusal = NonNullable<CareAppointment["refusal"]>;
type Admission = Result<VillageVisits, Refusal>;

function eligibleHelper(state: VillageNeedsState, book: HealthRegistry, row: CareBooking): boolean {
  if (lifePositionOf(state.life, row.helper)?.care !== "NONE") return false;
  const knownThrough = Math.min(row.from, state.life.instant);
  return !book.episodes.some(
    (episode) =>
      episode.resident === row.helper && episode.from <= knownThrough && row.from < episode.until,
  );
}

function reserve(
  state: VillageNeedsState,
  visits: VillageVisits,
  book: HealthRegistry,
  row: CareBooking,
): Admission {
  if (!row.accepted) return err("DECLINED");
  if (!eligibleHelper(state, book, row)) return err("HELPER_UNAVAILABLE");
  const span = { from: row.from, until: row.until, place: row.place, activity: "VISIT" } as const;
  const helper = planStay(state.foundation, visits, {
    ...span,
    resident: row.helper,
    eventId: row.helperStay,
  });
  if (!helper.ok) return err(helper.error.code);
  const dependent = planStay(state.foundation, helper.value.visits, {
    ...span,
    resident: row.dependent,
    eventId: row.dependentStay,
  });
  if (!dependent.ok) return err(dependent.error.code);
  return ok(dependent.value.visits);
}

function receivedMinutes(book: HealthRegistry, row: CareBooking, at: Instant): number {
  if (row.received === null) return 0;
  const stop = book.episodes.find(
    (episode) => episode.resident === row.helper && episode.from > row.from,
  );
  const end = Math.min(at, row.received.until, stop?.from ?? row.until);
  return div(Math.max(0, end - row.received.from), 60);
}

function appointment(
  book: HealthRegistry,
  row: CareBooking,
  at: Instant,
  result: Admission,
): CareAppointment {
  const { fact, helper, dependent, from, until } = row;
  return {
    fact,
    helper,
    dependent,
    from,
    until,
    reserved: result.ok ? div(until - from, 60) : 0,
    received: result.ok ? receivedMinutes(book, row, at) : 0,
    refusal: result.ok ? null : result.error,
  };
}

// A provisional VID-02 stay is already occupied when a later booking arrives.
// Preserve an earlier care commitment that had already shortened this activity.
function agendaDuringActivity(state: VillageNeedsState): VillageVisits {
  const { active, visits } = state;
  if (active === null || active.stay === null) return visits;
  const until = active.restriction?.reason === "CARE" ? active.restriction.at : active.stay.until;
  return sortVisits({ ...visits, stays: [...visits.stays, { ...active.stay, until }] });
}

/** Resolve all known claims before selecting the focal resident's private records. */
export function appointmentsOf(
  state: VillageNeedsState,
  book: HealthRegistry,
): readonly CareAppointment[] {
  const now = state.life.instant;
  const today = div(now, SECONDS_PER_DAY);
  const results: CareAppointment[] = [];
  let visits = agendaDuringActivity(state);
  for (const row of book.care) {
    if (row.bookedAt > now || div(row.from, SECONDS_PER_DAY) !== today) continue;
    const result = reserve(state, visits, book, row);
    if (result.ok) visits = result.value;
    if (row.dependent === state.resident || row.helper === state.resident) {
      results.push(appointment(book, row, now, result));
    }
  }
  return results;
}

// Profile 1, synthetic minutes. The 80/50 reference is the R09 closed control.
const BASE_MINUTES = { NONE: 0, PARTIAL: 40, FULL: 80 } as const;
const EPISODE_MINUTES = { INJURY: 80, ILLNESS: 80, INCAPACITY: 120 } as const;

/** A single minute of attention can cover concurrent needs of the same person only once. */
export function countCare(
  state: VillageNeedsState,
  dependency: CareDependency,
  active: readonly HealthEpisode[],
  appointments: readonly CareAppointment[],
): CareMinutes {
  let required: number = BASE_MINUTES[dependency];
  for (const episode of active) required = Math.max(required, EPISODE_MINUTES[episode.cause]);
  let reserved = 0;
  let received = 0;
  for (const row of appointments) {
    if (row.dependent !== state.resident) continue;
    reserved += row.reserved;
    received += row.received;
  }
  return { required, reserved, received, missing: Math.max(0, required - received) };
}
