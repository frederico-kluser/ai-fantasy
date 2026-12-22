/**
 * Housing move operations (ADR 0048, LAR-05): moving a resident with explicit
 * dependents to another home. Occupancy is a right separate from title and
 * use; every refused operation leaves the previous state untouched.
 */
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import { endHousingRight, housingChange } from "./housing-change.ts";
import { checkVillageHousing } from "./housing-check.ts";
import {
  activeRightsAtPlace,
  factInUse,
  housingFailure,
  housingPlaceExists,
  housingResidentExists,
  rightActiveAt,
  rightsChainAt,
  sortNumbers,
  strictlyIncreasing,
  validHousingInt,
} from "./housing-shared.ts";
import type {
  HousingChange,
  HousingEndCause,
  HousingError,
  HousingMoveRequest,
  HousingRight,
  HousingRightId,
  HousingTransition,
  VillageHousing,
} from "./housing-types.ts";
import type { ResidentId, VillagePlaceId } from "./ids.ts";

const OCCUPANCY_END_CAUSES: readonly HousingEndCause[] = [
  "CONTRACT_END",
  "VOLUNTARY_EXIT",
  "EVICTION",
  "TERM_END",
];

/** Active occupancy right of one resident at an instant, if any. */
export function activeOccupancyOf(
  housing: VillageHousing,
  resident: ResidentId,
  at: HousingRight["from"],
): HousingRight | undefined {
  return housing.rights.find(
    (right) => right.kind === "OCCUPANCY" && right.holder === resident && rightActiveAt(right, at),
  );
}

/** Construct one occupancy for a move or a birth. The housing replay verifies its origin. */
export function occupancyRight(
  id: number,
  holder: ResidentId,
  place: VillagePlaceId,
  at: HousingTransition["effectiveAt"],
): HousingRight {
  return {
    id: id as HousingRightId,
    kind: "OCCUPANCY",
    holder,
    place,
    scope: "DWELLING",
    from: at,
    until: null,
    transfer: "NONE",
    endCauses: OCCUPANCY_END_CAUSES,
    end: null,
  };
}

function moveTargetFailure(
  foundation: VillageFoundation,
  request: HousingMoveRequest,
): HousingError | null {
  if (!validHousingInt(request.fact)) {
    return housingFailure("INVALID_INPUT", { field: "fact", fact: request.fact });
  }
  if (!housingResidentExists(foundation, request.resident)) {
    return housingFailure("UNKNOWN_RESIDENT", { resident: request.resident });
  }
  if (!housingPlaceExists(foundation, request.to)) {
    return housingFailure("UNKNOWN_PLACE", { place: request.to });
  }
  if (itemAt(foundation.places, request.to).kind !== "HOME") {
    return housingFailure("INVALID_INPUT", { field: "to", place: request.to });
  }
  if (!validHousingInt(request.effectiveAt)) {
    return housingFailure("INVALID_INPUT", { field: "effectiveAt" });
  }
  return null;
}

function moveDependentsFailure(
  foundation: VillageFoundation,
  request: HousingMoveRequest,
): HousingError | null {
  if (!strictlyIncreasing(request.dependents)) {
    return housingFailure("INVALID_INPUT", { field: "dependents" });
  }
  if (request.dependents.includes(request.resident)) {
    return housingFailure("INVALID_INPUT", { field: "dependents", resident: request.resident });
  }
  for (const dependent of request.dependents) {
    if (!housingResidentExists(foundation, dependent)) {
      return housingFailure("UNKNOWN_RESIDENT", { resident: dependent });
    }
    const isChild = foundation.kinship.some(
      (bond) => bond.parent === request.resident && bond.child === dependent,
    );
    if (!isChild) {
      return housingFailure("INVALID_DEPENDENT", {
        resident: request.resident,
        holder: dependent,
        place: request.to,
      });
    }
  }
  return null;
}

function moverOccupancy(
  housing: VillageHousing,
  request: HousingMoveRequest,
  mover: ResidentId,
  principalPlace: VillagePlaceId,
): Result<HousingRight, HousingError> {
  const right = activeOccupancyOf(housing, mover, request.effectiveAt);
  if (right === undefined) {
    return err(housingFailure("NO_OCCUPANCY", { resident: mover, place: request.to }));
  }
  if (right.place !== principalPlace) {
    return err(
      housingFailure("INVALID_DEPENDENT", {
        resident: request.resident,
        holder: mover,
        place: right.place,
      }),
    );
  }
  if (right.place === request.to) {
    return err(
      housingFailure("INVALID_INPUT", {
        field: "to",
        place: request.to,
        resident: request.resident,
      }),
    );
  }
  if (!right.endCauses.includes("VOLUNTARY_EXIT")) {
    return err(
      housingFailure("RIGHT_NOT_ENDABLE", {
        right: right.id,
        holder: right.holder,
        place: right.place,
        chain: rightsChainAt(housing, right.place, request.effectiveAt),
      }),
    );
  }
  return ok(right);
}

function moveOccupancyFailure(
  housing: VillageHousing,
  request: HousingMoveRequest,
  movers: readonly ResidentId[],
): Result<readonly HousingRight[], HousingError> {
  const principal = activeOccupancyOf(housing, request.resident, request.effectiveAt);
  if (principal === undefined) {
    return err(housingFailure("NO_OCCUPANCY", { resident: request.resident, place: request.to }));
  }
  const rights: HousingRight[] = [];
  for (const mover of movers) {
    const right = moverOccupancy(housing, request, mover, principal.place);
    if (!right.ok) return right;
    rights.push(right.value);
  }
  return ok(rights);
}

function moveAuthorizationFailure(
  housing: VillageHousing,
  request: HousingMoveRequest,
  movers: readonly ResidentId[],
): HousingError | null {
  const target = activeRightsAtPlace(housing, request.to, request.effectiveAt);
  const title = target.find((right) => right.kind === "TITLE");
  if (title !== undefined && movers.includes(title.holder)) return null;
  const invited = target.some(
    (right) =>
      right.kind === "USE" && right.scope === "DWELLING" && right.holder === request.resident,
  );
  if (invited) return null;
  return housingFailure("MOVE_NOT_AUTHORIZED", {
    holder: request.resident,
    place: request.to,
    chain: rightsChainAt(housing, request.to, request.effectiveAt),
  });
}

function applyMove(
  foundation: VillageFoundation,
  housing: VillageHousing,
  request: HousingMoveRequest,
  oldRights: readonly HousingRight[],
  movers: readonly ResidentId[],
): Result<HousingChange, HousingError> {
  const created: HousingRight[] = [];
  let nextRight = housing.nextRight;
  for (const mover of movers) {
    created.push(occupancyRight(nextRight, mover, request.to, request.effectiveAt));
    nextRight += 1;
  }
  const oldIds = oldRights.map((right) => right.id);
  const modified = housing.rights.map((right) =>
    oldIds.includes(right.id)
      ? endHousingRight(right, request.fact, "VOLUNTARY_EXIT", request.effectiveAt)
      : right,
  );
  const transition: HousingTransition = {
    fact: request.fact,
    actor: request.resident,
    kind: "MOVE",
    place: request.to,
    effectiveAt: request.effectiveAt,
    created: created.map((right) => right.id),
    ended: sortNumbers(oldIds),
    residents: movers,
    cause: "VOLUNTARY_EXIT",
  };
  return housingChange(foundation, housing, [...modified, ...created], transition, nextRight);
}

/**
 * Moves one resident and explicit dependents to another home. Every mover ends
 * one active occupancy by VOLUNTARY_EXIT and receives a new occupancy right at
 * the destination; the destination must be titled by a mover or authorized by
 * a DWELLING use right of the principal. Dependents must be direct children of
 * the principal and currently live with them.
 */
export function moveWithDependents(
  foundation: VillageFoundation,
  housing: VillageHousing,
  request: HousingMoveRequest,
): Result<HousingChange, HousingError> {
  const current = checkVillageHousing(foundation, housing);
  if (!current.ok) return current;
  const failure =
    moveTargetFailure(foundation, request) ?? moveDependentsFailure(foundation, request);
  if (failure !== null) return err(failure);
  if (factInUse(housing, request.fact)) {
    return err(housingFailure("FACT_EXISTS", { fact: request.fact }));
  }
  const movers = sortNumbers([request.resident, ...request.dependents]);
  const oldRights = moveOccupancyFailure(housing, request, movers);
  if (!oldRights.ok) return oldRights;
  const authorization = moveAuthorizationFailure(housing, request, movers);
  if (authorization !== null) return err(authorization);
  return applyMove(foundation, housing, request, oldRights.value, movers);
}
