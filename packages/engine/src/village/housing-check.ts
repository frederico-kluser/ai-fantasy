/**
 * Semantic validation of the housing-rights state (ADR 0048, LAR-05). Shape is
 * checked by the strict schema; here rights, costs, exclusive titles, one
 * active occupancy per resident and house capacity over time are checked, and
 * the record checks of transitions, notices and end references are composed.
 */
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import { checkHousingAuthority } from "./housing-authority.ts";
import {
  checkHousingEndReferences,
  checkHousingNotices,
  checkHousingTransitions,
} from "./housing-check-records.ts";
import {
  activeHousingRights,
  activeRightsAtPlace,
  housingFailure,
  housingPlaceExists,
  housingResidentExists,
  rightsChainAt,
  validHousingInt,
} from "./housing-shared.ts";
import {
  HOUSING_END_CAUSES,
  type HousingCost,
  type HousingEndCause,
  type HousingError,
  type HousingRight,
  type HousingRightKind,
  type HousingScope,
  type HousingTransferAuthorization,
  type VillageHousing,
  type VillageHousingOpening,
} from "./housing-types.ts";

const SCOPES_BY_KIND: Record<HousingRightKind, readonly HousingScope[]> = {
  TITLE: ["WHOLE"],
  USE: ["DWELLING", "WORK"],
  POSSESSION: ["CUSTODY"],
  OCCUPANCY: ["DWELLING"],
};

const TRANSFER_BY_KIND: Record<HousingRightKind, HousingTransferAuthorization> = {
  TITLE: "HOLDER",
  USE: "NONE",
  POSSESSION: "NONE",
  OCCUPANCY: "NONE",
};

const END_CAUSES_BY_KIND: Record<HousingRightKind, readonly HousingEndCause[]> = {
  TITLE: ["TRANSFER"],
  USE: ["TRANSFER", "CONTRACT_END", "VOLUNTARY_EXIT", "TERM_END"],
  POSSESSION: ["TRANSFER", "CONTRACT_END", "VOLUNTARY_EXIT", "TERM_END"],
  OCCUPANCY: ["CONTRACT_END", "VOLUNTARY_EXIT", "EVICTION", "TERM_END"],
};

function invalidRight(right: HousingRight, field: string): HousingError {
  return housingFailure("INVALID_RIGHT", { right: right.id, field });
}

function canonicalCauses(causes: readonly HousingEndCause[]): boolean {
  let previous = -1;
  for (const cause of causes) {
    const index = HOUSING_END_CAUSES.indexOf(cause);
    if (index <= previous) return false;
    previous = index;
  }
  return true;
}

function endCausesFailure(right: HousingRight): HousingError | null {
  const allowed = END_CAUSES_BY_KIND[right.kind];
  const causes = right.endCauses;
  const subset = causes.length > 0 && canonicalCauses(causes);
  if (!subset || !causes.every((cause) => allowed.includes(cause))) {
    return invalidRight(right, "endCauses");
  }
  const exact = right.kind !== "TITLE" && right.kind !== "OCCUPANCY";
  return exact || causes.length === allowed.length ? null : invalidRight(right, "endCauses");
}

function rightEndFailure(right: HousingRight): HousingError | null {
  const end = right.end;
  if (end === null) return null;
  const validValidity =
    validHousingInt(end.at) &&
    end.at >= right.from &&
    (right.until === null || end.at <= right.until);
  if (!validValidity || !right.endCauses.includes(end.cause) || !validHousingInt(end.fact)) {
    return invalidRight(right, "end");
  }
  return null;
}

function rightValidityFailure(right: HousingRight): HousingError | null {
  if (!validHousingInt(right.from)) return invalidRight(right, "validity");
  if (right.until === null) return null;
  if (
    right.kind === "TITLE" ||
    right.kind === "OCCUPANCY" ||
    !right.endCauses.includes("TERM_END")
  ) {
    return invalidRight(right, "until");
  }
  if (!validHousingInt(right.until) || right.until <= right.from) {
    return invalidRight(right, "validity");
  }
  return null;
}

function rightKindFailure(right: HousingRight): HousingError | null {
  if (!SCOPES_BY_KIND[right.kind].includes(right.scope)) return invalidRight(right, "scope");
  if (right.transfer !== TRANSFER_BY_KIND[right.kind]) return invalidRight(right, "transfer");
  return null;
}

function rightBasicsFailure(
  foundation: VillageFoundation,
  right: HousingRight,
): HousingError | null {
  if (!housingResidentExists(foundation, right.holder)) {
    return housingFailure("UNKNOWN_RESIDENT", { resident: right.holder, right: right.id });
  }
  if (!housingPlaceExists(foundation, right.place)) {
    return housingFailure("UNKNOWN_PLACE", { place: right.place, right: right.id });
  }
  return (
    rightValidityFailure(right) ??
    rightKindFailure(right) ??
    endCausesFailure(right) ??
    rightEndFailure(right)
  );
}

function rightsFailure(
  foundation: VillageFoundation,
  housing: VillageHousing,
): HousingError | null {
  if (housing.nextRight !== housing.rights.length) {
    return housingFailure("INVALID_RIGHT", { field: "rights" });
  }
  for (const [index, right] of housing.rights.entries()) {
    if (right.id !== index) return invalidRight(right, "id");
    const failure = rightBasicsFailure(foundation, right);
    if (failure !== null) return failure;
  }
  return null;
}

function costFailure(
  foundation: VillageFoundation,
  cost: HousingCost,
  previous: number,
): HousingError | null {
  if (!validHousingInt(cost.place) || cost.place <= previous || !validHousingInt(cost.amount)) {
    return housingFailure("INVALID_HOUSING_OPENING", { field: "costs", place: cost.place });
  }
  if (!housingPlaceExists(foundation, cost.place)) {
    return housingFailure("INVALID_HOUSING_OPENING", { field: "costs", place: cost.place });
  }
  if (itemAt(foundation.places, cost.place).kind !== "HOME") {
    return housingFailure("INVALID_HOUSING_OPENING", { field: "costs", place: cost.place });
  }
  return null;
}

function costsFailure(
  foundation: VillageFoundation,
  costs: readonly HousingCost[],
): HousingError | null {
  let previous = -1;
  for (const cost of costs) {
    const failure = costFailure(foundation, cost, previous);
    if (failure !== null) return failure;
    previous = cost.place;
  }
  return null;
}

function titleFailure(housing: VillageHousing): HousingError | null {
  for (const right of housing.rights) {
    if (right.kind !== "TITLE") continue;
    const active = activeRightsAtPlace(housing, right.place, right.from).filter(
      (candidate) => candidate.kind === "TITLE",
    );
    if (active.length > 1) {
      return housingFailure("TITLE_CONFLICT", {
        place: right.place,
        right: right.id,
        chain: rightsChainAt(housing, right.place, right.from),
      });
    }
  }
  return null;
}

function openingMatches(foundation: VillageFoundation, right: HousingRight): boolean {
  if (right.from !== 0) return false;
  const owner = foundation.ownerships[right.id];
  if (owner !== undefined) {
    return right.kind === "TITLE" && owner.place === right.place && owner.resident === right.holder;
  }
  const resident = foundation.residences[right.id - foundation.ownerships.length];
  if (resident === undefined || right.kind !== "OCCUPANCY") return false;
  return (
    resident.resident === right.holder &&
    foundation.households[resident.household]?.home === right.place
  );
}

// A lost founding right must not be disguised by renumbering a later grant.
function originFailure(
  foundation: VillageFoundation,
  housing: VillageHousing,
): HousingError | null {
  const initial = foundation.ownerships.length + foundation.residences.length;
  if (housing.rights.length < initial)
    return housingFailure("INVALID_HOUSING", { field: "foundation" });
  const created = new Set(housing.transitions.flatMap((change) => change.created));
  for (const right of housing.rights) {
    if (right.id < initial && !openingMatches(foundation, right)) {
      return invalidRight(right, "foundation");
    }
    if (created.has(right.id) !== right.id >= initial) return invalidRight(right, "created");
  }
  return checkHousingAuthority(foundation, housing, initial);
}

function occupancyConflictFailure(housing: VillageHousing): HousingError | null {
  for (const right of housing.rights) {
    if (right.kind !== "OCCUPANCY") continue;
    const active = activeHousingRights(housing, right.from).filter(
      (candidate) => candidate.kind === "OCCUPANCY" && candidate.holder === right.holder,
    );
    if (active.length > 1) {
      return housingFailure("OCCUPANCY_CONFLICT", {
        resident: right.holder,
        place: right.place,
        chain: rightsChainAt(housing, right.place, right.from),
      });
    }
  }
  return null;
}

function capacityFailure(
  foundation: VillageFoundation,
  housing: VillageHousing,
): HousingError | null {
  for (const right of housing.rights) {
    if (right.kind !== "OCCUPANCY") continue;
    const place = itemAt(foundation.places, right.place);
    const count = activeHousingRights(housing, right.from).filter(
      (candidate) => candidate.kind === "OCCUPANCY" && candidate.place === right.place,
    ).length;
    if (count > place.capacity) {
      return housingFailure("CAPACITY_EXCEEDED", {
        place: right.place,
        capacity: place.capacity,
        count,
        chain: rightsChainAt(housing, right.place, right.from),
      });
    }
  }
  return null;
}

/** Checks opening shape without the foundation: canonical order and amount. */
export function checkHousingOpeningShape(opening: VillageHousingOpening): HousingError | null {
  let previous = -1;
  for (const cost of opening.costs) {
    if (!validHousingInt(cost.place) || cost.place <= previous || !validHousingInt(cost.amount)) {
      return housingFailure("INVALID_HOUSING_OPENING", { field: "costs", place: cost.place });
    }
    previous = cost.place;
  }
  return null;
}

/**
 * Checks an opening against the foundation: canonical costs on existing homes.
 * A non-home place, unknown place or unordered cost is INVALID_HOUSING_OPENING.
 */
export function checkHousingOpening(
  foundation: VillageFoundation,
  opening: VillageHousingOpening,
): HousingError | null {
  const shape = checkHousingOpeningShape(opening);
  if (shape !== null) return shape;
  return costsFailure(foundation, opening.costs);
}

/**
 * Checks one housing state against the foundation: rights, costs, transitions,
 * notices, exclusive titles, one occupancy per resident and capacity over time.
 * Returns the same document or the first typed failure naming the rights chain.
 */
export function checkVillageHousing(
  foundation: VillageFoundation,
  housing: VillageHousing,
): Result<VillageHousing, HousingError> {
  const failure =
    costsFailure(foundation, housing.costs) ??
    rightsFailure(foundation, housing) ??
    checkHousingTransitions(foundation, housing) ??
    checkHousingNotices(foundation, housing) ??
    checkHousingEndReferences(housing) ??
    titleFailure(housing) ??
    occupancyConflictFailure(housing) ??
    capacityFailure(foundation, housing) ??
    originFailure(foundation, housing);
  return failure === null ? ok(housing) : err(failure);
}
