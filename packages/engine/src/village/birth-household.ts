/** The current address comes only from LAR-05, never the founding residence. */
import { err, ok } from "../domain/result.ts";
import type { BirthMove } from "./birth-schema.ts";
import { lost } from "./birth-support.ts";
import type { BirthResult, VillageBirthEvent, VillageBirthState } from "./birth-types.ts";
import { housingChange } from "./housing-change.ts";
import { activeOccupancyOf, moveWithDependents, occupancyRight } from "./housing-occupancy.ts";
import type { HousingTransition } from "./housing-types.ts";
import type { HouseholdId, ResidentId } from "./ids.ts";

/** A missing or ambiguous home is a pending assignment, never a guessed household. */
export function homeOf(state: VillageBirthState, resident: ResidentId): HouseholdId | null {
  const right = activeOccupancyOf(state.housing, resident, state.life.instant);
  if (right === undefined) return null;
  const homes = state.foundation.households.filter((household) => household.home === right.place);
  return homes.length === 1 ? (homes[0]?.id ?? null) : null;
}

/** The LAR-05 operation decides permission, title, dependents and capacity. */
export function moveCase(
  state: VillageBirthState,
  change: BirthMove,
): BirthResult<VillageBirthState> {
  const { fact, at, resident, dependents, to } = change;
  if ([resident, ...dependents].some((id) => lost(state, id)))
    return err({ code: "INACTIVE_RESIDENT" });
  const moved = moveWithDependents(state.foundation, state.housing, {
    fact,
    resident,
    dependents,
    to,
    effectiveAt: at,
  });
  if (!moved.ok) return moved;
  const updated = { ...state, housing: moved.value.housing };
  const cases = state.cases.map((row) =>
    row.finishedAt === null ? { ...row, household: homeOf(updated, row.carrier) } : row,
  );
  return ok({ ...updated, cases });
}

/** Settle one occupancy if the home has space. Preserve both kinds of unplaced birth. */
export function admitChild(
  state: VillageBirthState,
  record: VillageBirthEvent,
): BirthResult<VillageBirthState> {
  const { foundation, housing, births } = state;
  const { fact, at, household, resident, carrier } = record;
  if (household === null) return ok({ ...state, births: [...births, record] });
  const place = foundation.households[household]?.home;
  if (place === undefined) return err({ code: "INVALID_BIRTH" });
  const right = occupancyRight(housing.nextRight, resident, place, at);
  const transition: HousingTransition = {
    kind: "BIRTH",
    fact,
    actor: carrier,
    place,
    effectiveAt: at,
    created: [right.id],
    ended: [],
    residents: [resident],
    cause: null,
  };
  const accepted = housingChange(
    foundation,
    housing,
    [...housing.rights, right],
    transition,
    housing.nextRight + 1,
  );
  if (!accepted.ok) {
    if (accepted.error.code !== "CAPACITY_EXCEEDED") return accepted;
    return ok({ ...state, births: [...births, { ...record, housing: "FULL" }] });
  }
  return ok({
    ...state,
    housing: accepted.value.housing,
    births: [...births, { ...record, housing: "SETTLED" }],
  });
}
