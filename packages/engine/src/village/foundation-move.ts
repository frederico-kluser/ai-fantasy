/**
 * Domestic residence change of the foundation contract (ADR 0040, LAR-01). The
 * resident keeps the same identity and id; only the residence bond moves to
 * another household, after existence and capacity checks. Presence, entry
 * permission and ownership are independent and stay untouched.
 */
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { checkVillageFoundation } from "./foundation-check.ts";
import { foundationFailure, householdExists, residentExists } from "./foundation-shared.ts";
import type {
  FoundationError,
  ResidenceBond,
  ResidenceMove,
  ResidenceMoveResult,
  VillageFoundation,
} from "./foundation-types.ts";
import type { VillagePlaceId } from "./ids.ts";

function residenceCountAt(foundation: VillageFoundation, home: VillagePlaceId): number {
  let count = 0;
  for (const residence of foundation.residences) {
    if (itemAt(foundation.households, residence.household).home === home) count += 1;
  }
  return count;
}

function moveTargetFailure(
  foundation: VillageFoundation,
  move: ResidenceMove,
): FoundationError | null {
  const bond = {
    kind: "RESIDENCE",
    resident: move.resident,
    household: move.household,
  } as const;
  if (!residentExists(foundation, move.resident)) {
    return foundationFailure("UNKNOWN_RESIDENT", { bond });
  }
  if (!householdExists(foundation, move.household)) {
    return foundationFailure("UNKNOWN_HOUSEHOLD", { bond });
  }
  return null;
}

function moveCapacityFailure(
  foundation: VillageFoundation,
  move: ResidenceMove,
  current: ResidenceBond,
): FoundationError | null {
  const sourceHome = itemAt(foundation.households, current.household).home;
  const targetHome = itemAt(foundation.households, move.household).home;
  const kept = sourceHome === targetHome ? 1 : 0;
  const count = residenceCountAt(foundation, targetHome) - kept + 1;
  const place = itemAt(foundation.places, targetHome);
  if (count <= place.capacity) return null;
  return foundationFailure("CAPACITY_EXCEEDED", {
    bond: { kind: "RESIDENCE", resident: move.resident, household: move.household },
    place: targetHome,
    capacity: place.capacity,
    count,
  });
}

/**
 * Moves one resident to another household's home. A missing resident,
 * household or existing residence and a destination over capacity return typed
 * failures; the original foundation stays unchanged on every refusal. Moving
 * to the current household returns the same foundation.
 */
export function moveResidence(
  foundation: VillageFoundation,
  move: ResidenceMove,
): Result<ResidenceMoveResult, FoundationError> {
  const checked = checkVillageFoundation(foundation);
  if (!checked.ok) return checked;
  const targetFailure = moveTargetFailure(foundation, move);
  if (targetFailure !== null) return err(targetFailure);
  const current = foundation.residences.find((candidate) => candidate.resident === move.resident);
  if (current === undefined) {
    return err(foundationFailure("NO_RESIDENCE", { resident: move.resident }));
  }
  if (current.household === move.household) {
    return ok({ foundation, residence: current });
  }
  const capacityFailure = moveCapacityFailure(foundation, move, current);
  if (capacityFailure !== null) return err(capacityFailure);
  const residence: ResidenceBond = { resident: move.resident, household: move.household };
  const residences = foundation.residences.map((candidate) =>
    candidate.resident === move.resident ? residence : candidate,
  );
  return ok({ foundation: { ...foundation, residences }, residence });
}
