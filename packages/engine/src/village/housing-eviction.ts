/**
 * Voluntary exit and eviction operations (ADR 0048, LAR-05). An exit is the
 * holder ending their own occupancy; an eviction needs the active title holder
 * and an occupancy right that allows EVICTION. Neither removes the resident.
 */
import { err, ok, type Result } from "../domain/result.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import { endHousingRight, housingChange } from "./housing-change.ts";
import { checkVillageHousing } from "./housing-check.ts";
import { activeOccupancyOf } from "./housing-occupancy.ts";
import {
  activeRightsAtPlace,
  factInUse,
  housingFailure,
  housingPlaceExists,
  housingResidentExists,
  rightActiveAt,
  rightsChainAt,
  validHousingInt,
} from "./housing-shared.ts";
import type {
  HousingChange,
  HousingError,
  HousingEvictionRequest,
  HousingExitRequest,
  HousingRight,
  HousingTransition,
  VillageHousing,
} from "./housing-types.ts";

function exitInputFailure(
  foundation: VillageFoundation,
  request: HousingExitRequest,
): HousingError | null {
  if (!validHousingInt(request.fact)) {
    return housingFailure("INVALID_INPUT", { field: "fact", fact: request.fact });
  }
  if (!housingResidentExists(foundation, request.resident)) {
    return housingFailure("UNKNOWN_RESIDENT", { resident: request.resident });
  }
  if (!validHousingInt(request.effectiveAt)) {
    return housingFailure("INVALID_INPUT", { field: "effectiveAt" });
  }
  return null;
}

function exitOccupancy(
  housing: VillageHousing,
  request: HousingExitRequest,
): Result<HousingRight, HousingError> {
  const occupancy = activeOccupancyOf(housing, request.resident, request.effectiveAt);
  if (occupancy === undefined) {
    return err(housingFailure("NO_OCCUPANCY", { resident: request.resident }));
  }
  if (!occupancy.endCauses.includes("VOLUNTARY_EXIT")) {
    return err(
      housingFailure("RIGHT_NOT_ENDABLE", {
        right: occupancy.id,
        holder: occupancy.holder,
        place: occupancy.place,
        chain: rightsChainAt(housing, occupancy.place, request.effectiveAt),
      }),
    );
  }
  return ok(occupancy);
}

/** Ends the resident's active occupancy by VOLUNTARY_EXIT; the resident stays. */
export function exitHousing(
  foundation: VillageFoundation,
  housing: VillageHousing,
  request: HousingExitRequest,
): Result<HousingChange, HousingError> {
  const current = checkVillageHousing(foundation, housing);
  if (!current.ok) return current;
  const failure = exitInputFailure(foundation, request);
  if (failure !== null) return err(failure);
  if (factInUse(housing, request.fact)) {
    return err(housingFailure("FACT_EXISTS", { fact: request.fact }));
  }
  const target = exitOccupancy(housing, request);
  if (!target.ok) return target;
  const occupancy = target.value;
  const modified = housing.rights.map((right) =>
    right.id === occupancy.id
      ? endHousingRight(right, request.fact, "VOLUNTARY_EXIT", request.effectiveAt)
      : right,
  );
  const transition: HousingTransition = {
    fact: request.fact,
    actor: request.resident,
    kind: "EXIT",
    place: occupancy.place,
    effectiveAt: request.effectiveAt,
    created: [],
    ended: [occupancy.id],
    residents: [request.resident],
    cause: "VOLUNTARY_EXIT",
  };
  return housingChange(foundation, housing, modified, transition, housing.nextRight);
}

function evictionInputFailure(
  foundation: VillageFoundation,
  request: HousingEvictionRequest,
): HousingError | null {
  if (!validHousingInt(request.fact)) {
    return housingFailure("INVALID_INPUT", { field: "fact", fact: request.fact });
  }
  if (!housingResidentExists(foundation, request.requester)) {
    return housingFailure("UNKNOWN_RESIDENT", { resident: request.requester });
  }
  if (!housingResidentExists(foundation, request.resident)) {
    return housingFailure("UNKNOWN_RESIDENT", { resident: request.resident });
  }
  if (!housingPlaceExists(foundation, request.place)) {
    return housingFailure("UNKNOWN_PLACE", { place: request.place });
  }
  if (!validHousingInt(request.effectiveAt)) {
    return housingFailure("INVALID_INPUT", { field: "effectiveAt" });
  }
  return null;
}

function evictionOccupancy(
  housing: VillageHousing,
  request: HousingEvictionRequest,
  chain: readonly HousingRight["id"][],
): Result<HousingRight, HousingError> {
  const occupancy = housing.rights.find(
    (right) =>
      right.kind === "OCCUPANCY" &&
      right.holder === request.resident &&
      right.place === request.place &&
      rightActiveAt(right, request.effectiveAt),
  );
  if (occupancy === undefined) {
    return err(
      housingFailure("NO_OCCUPANCY", {
        resident: request.resident,
        place: request.place,
        chain,
      }),
    );
  }
  return ok(occupancy);
}

function evictionAuthorityFailure(
  housing: VillageHousing,
  request: HousingEvictionRequest,
  chain: readonly HousingRight["id"][],
): HousingError | null {
  const title = activeRightsAtPlace(housing, request.place, request.effectiveAt).find(
    (right) => right.kind === "TITLE" && right.holder === request.requester,
  );
  if (title === undefined) {
    return housingFailure("EVICTION_NOT_AUTHORIZED", {
      holder: request.requester,
      resident: request.resident,
      place: request.place,
      chain,
    });
  }
  return null;
}

function evictionCauseFailure(
  occupancy: HousingRight,
  chain: readonly HousingRight["id"][],
): HousingError | null {
  if (!occupancy.endCauses.includes("EVICTION")) {
    return housingFailure("RIGHT_NOT_ENDABLE", {
      right: occupancy.id,
      holder: occupancy.holder,
      place: occupancy.place,
      chain,
    });
  }
  return null;
}

function applyEviction(
  foundation: VillageFoundation,
  housing: VillageHousing,
  request: HousingEvictionRequest,
  occupancy: HousingRight,
): Result<HousingChange, HousingError> {
  const modified = housing.rights.map((right) =>
    right.id === occupancy.id
      ? endHousingRight(right, request.fact, "EVICTION", request.effectiveAt)
      : right,
  );
  const transition: HousingTransition = {
    fact: request.fact,
    actor: request.requester,
    kind: "EVICTION",
    place: request.place,
    effectiveAt: request.effectiveAt,
    created: [],
    ended: [occupancy.id],
    residents: [request.resident],
    cause: "EVICTION",
  };
  return housingChange(foundation, housing, modified, transition, housing.nextRight);
}

/**
 * Evicts one occupant at the request of the active title holder. The occupancy
 * right must allow EVICTION; a requester without the title receives
 * EVICTION_NOT_AUTHORIZED and the chain of rights that was checked. The evicted
 * resident keeps the same id, all other rights and an observable situation.
 */
export function evictResident(
  foundation: VillageFoundation,
  housing: VillageHousing,
  request: HousingEvictionRequest,
): Result<HousingChange, HousingError> {
  const current = checkVillageHousing(foundation, housing);
  if (!current.ok) return current;
  const failure = evictionInputFailure(foundation, request);
  if (failure !== null) return err(failure);
  if (factInUse(housing, request.fact)) {
    return err(housingFailure("FACT_EXISTS", { fact: request.fact }));
  }
  const chain = rightsChainAt(housing, request.place, request.effectiveAt);
  const occupancy = evictionOccupancy(housing, request, chain);
  if (!occupancy.ok) return occupancy;
  const authority = evictionAuthorityFailure(housing, request, chain);
  if (authority !== null) return err(authority);
  const cause = evictionCauseFailure(occupancy.value, chain);
  if (cause !== null) return err(cause);
  return applyEviction(foundation, housing, request, occupancy.value);
}
