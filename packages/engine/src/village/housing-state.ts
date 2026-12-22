/**
 * Opening of the village housing registry from the LAR-01 foundation (ADR 0048,
 * LAR-05). Ownership bonds become exclusive title rights and residence bonds
 * become occupancy rights, all from instant zero; declared costs come from the
 * opening document. The foundation stays untouched.
 */
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import { checkVillageFoundation } from "./foundation-check.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import { checkHousingOpening } from "./housing-check.ts";
import { housingFailure } from "./housing-shared.ts";
import {
  HOUSING_FORMAT_VERSION,
  type HousingError,
  type HousingRight,
  type HousingRightId,
  type VillageHousing,
  type VillageHousingOpening,
} from "./housing-types.ts";

const ZERO = 0 as Instant;

const OCCUPANCY_END_CAUSES = ["CONTRACT_END", "VOLUNTARY_EXIT", "EVICTION", "TERM_END"] as const;

function titleRights(foundation: VillageFoundation): readonly HousingRight[] {
  return foundation.ownerships.map((bond, index) => ({
    id: index as HousingRightId,
    kind: "TITLE" as const,
    holder: bond.resident,
    place: bond.place,
    scope: "WHOLE" as const,
    from: ZERO,
    until: null,
    transfer: "HOLDER" as const,
    endCauses: ["TRANSFER" as const],
    end: null,
  }));
}

function occupancyRights(foundation: VillageFoundation, firstId: number): readonly HousingRight[] {
  return foundation.residences.map((bond, index) => ({
    id: (firstId + index) as HousingRightId,
    kind: "OCCUPANCY" as const,
    holder: bond.resident,
    place: itemAt(foundation.households, bond.household).home,
    scope: "DWELLING" as const,
    from: ZERO,
    until: null,
    transfer: "NONE" as const,
    endCauses: OCCUPANCY_END_CAUSES,
    end: null,
  }));
}

/**
 * Opens the housing registry over a checked foundation and a canonical opening.
 * Title and occupancy rights start at zero; the original foundation is not
 * modified and every refusal leaves no registry behind.
 */
export function createVillageHousing(
  foundation: VillageFoundation,
  opening: VillageHousingOpening,
): Result<VillageHousing, HousingError> {
  const checked = checkVillageFoundation(foundation);
  if (!checked.ok) return err(housingFailure("INVALID_FOUNDATION", { field: "foundation" }));
  const openingFailure = checkHousingOpening(foundation, opening);
  if (openingFailure !== null) return err(openingFailure);
  const titles = titleRights(foundation);
  const occupancy = occupancyRights(foundation, titles.length);
  const rights = [...titles, ...occupancy];
  return ok({
    formatVersion: HOUSING_FORMAT_VERSION,
    costs: opening.costs.map((cost) => ({ ...cost })),
    rights,
    transitions: [],
    notices: [],
    nextRight: rights.length,
  });
}
