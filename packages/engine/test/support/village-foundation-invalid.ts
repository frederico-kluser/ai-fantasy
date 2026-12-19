/**
 * Invalid foundation fixtures for LAR-01: a missing reference in each initial
 * bond and the impossible family cycles. Every case starts from the synthetic
 * two-family foundation and expects a typed failure naming its bond.
 */
import type { FoundationError, VillageFoundation } from "../../src/village/foundation.ts";
import {
  baseFoundation,
  foundationWithPlace,
  householdId,
  occupancyOf,
  ownershipOf,
  parentOf,
  placeId,
  residenceOf,
  residentId,
} from "./village-foundation.ts";

export interface InvalidFoundationRow {
  readonly name: string;
  readonly raw: unknown;
  readonly error: FoundationError;
}

function missingParentRow(): InvalidFoundationRow {
  const base = baseFoundation();
  return {
    name: "parent bond",
    raw: {
      ...base,
      kinship: [...base.kinship.slice(0, -1), parentOf(99, 4)],
    },
    error: {
      code: "UNKNOWN_RESIDENT",
      bond: { kind: "PARENT", parent: residentId(99), child: residentId(4) },
    },
  };
}

function missingResidenceResidentRow(): InvalidFoundationRow {
  const base = baseFoundation();
  return {
    name: "residence resident",
    raw: {
      ...base,
      residences: [...base.residences, residenceOf(99, 0)],
    },
    error: {
      code: "UNKNOWN_RESIDENT",
      bond: { kind: "RESIDENCE", resident: residentId(99), household: householdId(0) },
    },
  };
}

function missingResidenceHouseholdRow(): InvalidFoundationRow {
  const base = baseFoundation();
  const residences = base.residences.map((bond, index) =>
    index === 0 ? { ...bond, household: householdId(99) } : bond,
  );
  return {
    name: "residence household",
    raw: { ...base, residences },
    error: {
      code: "UNKNOWN_HOUSEHOLD",
      bond: { kind: "RESIDENCE", resident: residentId(0), household: householdId(99) },
    },
  };
}

function missingOwnershipResidentRow(): InvalidFoundationRow {
  const base = baseFoundation();
  return {
    name: "ownership resident",
    raw: {
      ...base,
      ownerships: [{ resident: residentId(99), place: placeId(0) }, ...base.ownerships.slice(1)],
    },
    error: {
      code: "UNKNOWN_RESIDENT",
      bond: { kind: "OWNERSHIP", resident: residentId(99), place: placeId(0) },
    },
  };
}

function missingOwnershipPlaceRow(): InvalidFoundationRow {
  const base = baseFoundation();
  return {
    name: "ownership place",
    raw: {
      ...base,
      ownerships: [...base.ownerships.slice(0, -1), ownershipOf(4, 99)],
    },
    error: {
      code: "UNKNOWN_PLACE",
      bond: { kind: "OWNERSHIP", resident: residentId(4), place: placeId(99) },
    },
  };
}

function missingAccessRow(): InvalidFoundationRow {
  const base = baseFoundation();
  const home = base.places[0];
  if (home === undefined) throw new Error("base foundation has no home");
  return {
    name: "access",
    raw: foundationWithPlace(base, 0, {
      allowed: [...home.allowed, residentId(99)],
    }),
    error: {
      code: "UNKNOWN_RESIDENT",
      bond: { kind: "ACCESS", resident: residentId(99), place: placeId(0) },
    },
  };
}

function missingOfferKnowledgeRow(): InvalidFoundationRow {
  return {
    name: "offer knowledge",
    raw: foundationWithPlace(baseFoundation(), 3, {
      offers: [{ kind: "WORK", knownBy: [residentId(0), residentId(4), residentId(99)] }],
    }),
    error: {
      code: "UNKNOWN_RESIDENT",
      bond: {
        kind: "OFFER_KNOWLEDGE",
        resident: residentId(99),
        place: placeId(3),
        offer: "WORK",
      },
    },
  };
}

function missingOccupancyRow(): InvalidFoundationRow {
  return {
    name: "occupancy",
    raw: foundationWithPlace(baseFoundation(), 2, {
      occupancy: [occupancyOf(99, 0, 100)],
    }),
    error: {
      code: "UNKNOWN_RESIDENT",
      bond: { kind: "OCCUPANCY", resident: residentId(99), place: placeId(2) },
    },
  };
}

function missingHouseholdHomeRow(): InvalidFoundationRow {
  const base = baseFoundation();
  return {
    name: "household home",
    raw: {
      ...base,
      households: [{ id: householdId(0), home: placeId(99) }, ...base.households.slice(1)],
    },
    error: {
      code: "UNKNOWN_PLACE",
      bond: { kind: "HOUSEHOLD_HOME", household: householdId(0), place: placeId(99) },
    },
  };
}

/** Missing-reference cases for each initial bond and household home. */
export function missingReferenceRows(): readonly InvalidFoundationRow[] {
  return [
    missingParentRow(),
    missingResidenceResidentRow(),
    missingResidenceHouseholdRow(),
    missingOwnershipResidentRow(),
    missingOwnershipPlaceRow(),
    missingAccessRow(),
    missingOfferKnowledgeRow(),
    missingOccupancyRow(),
    missingHouseholdHomeRow(),
  ];
}

function cycleFoundation(): VillageFoundation {
  return {
    ...baseFoundation(),
    kinship: [
      parentOf(0, 2),
      parentOf(1, 2),
      parentOf(2, 0),
      parentOf(3, 0),
      parentOf(4, 6),
      parentOf(5, 6),
      parentOf(7, 4),
    ],
  };
}

function selfParentFoundation(): VillageFoundation {
  return {
    ...baseFoundation(),
    kinship: [
      parentOf(0, 0),
      parentOf(0, 2),
      parentOf(1, 2),
      parentOf(3, 0),
      parentOf(4, 6),
      parentOf(5, 6),
      parentOf(7, 4),
    ],
  };
}

/** Family cycle cases, including the impossible self-parent. */
export function cycleRows(): readonly InvalidFoundationRow[] {
  return [
    {
      name: "two residents",
      raw: cycleFoundation(),
      error: {
        code: "FAMILY_CYCLE",
        bond: { kind: "PARENT", parent: residentId(2), child: residentId(0) },
      },
    },
    {
      name: "a resident of themself",
      raw: selfParentFoundation(),
      error: {
        code: "FAMILY_CYCLE",
        bond: { kind: "PARENT", parent: residentId(0), child: residentId(0) },
      },
    },
  ];
}
