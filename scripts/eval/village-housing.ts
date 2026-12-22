/**
 * Reproducible housing-rights case for LAR-05. It reads the LAR-01 foundation
 * and the opening in eval/village/housing/domestic.json, then observes an
 * invitation, a title sale that preserves an active use right and rejects its
 * revocation without cause, notices learned after the effect date, an eviction
 * without authority and with authority, a move with a dependent, the registry
 * by period and the final closure. No clock, randomness, network or model is used.
 */
import { isDeepStrictEqual } from "node:util";

import {
  checkVillageHousing,
  createVillageHousing,
  evictResident,
  grantHousingRight,
  hashState,
  housingSituation,
  moveWithDependents,
  noticesOfResident,
  occupancyTransitionsOf,
  parseVillageHousing,
  recordHousingNotice,
  rightsAt,
  rightsInPeriod,
  transferHousingTitle,
  transitionsInPeriod,
  type HousingError,
  type HousingRight,
  type VillageFoundation,
  type VillageHousing,
} from "@ai-fantasy/engine";
import {
  activeRight,
  factId,
  failureOf,
  houseFields,
  instant,
  loadFoundation,
  loadFoundationRaw,
  loadOpening,
  loadOpeningRaw,
  placeId,
  residentId,
  unwrap,
} from "./village-housing-support.ts";

export { loadFoundation, loadFoundationRaw, loadOpening, loadOpeningRaw };

const SOLD_AT = 1000;
const EVICTED_AT = 2000;
const MOVED_AT = 2500;

function openingEvidence(
  foundation: VillageFoundation,
  housing: VillageHousing,
): {
  readonly rights: number;
  readonly houses: readonly ReturnType<typeof houseFields>[];
} {
  return {
    rights: housing.rights.length,
    houses: [
      houseFields(foundation, housing, 0, 0),
      houseFields(foundation, housing, 1, 0),
      houseFields(foundation, housing, 2, 0),
    ],
  };
}

function grantUseCase(foundation: VillageFoundation, housing: VillageHousing) {
  const granted = unwrap(
    grantHousingRight(foundation, housing, {
      fact: factId(100),
      place: placeId(0),
      grantor: residentId(0),
      holder: residentId(3),
      kind: "USE",
      scope: "DWELLING",
      effectiveAt: instant(0),
      until: instant(1_000_000),
      endCauses: ["CONTRACT_END", "VOLUNTARY_EXIT", "TERM_END"],
    }),
  );
  const useRight = activeRight(granted.housing, 3, "USE", 0);
  return {
    housing: granted.housing,
    useRight,
    evidence: {
      fact: granted.transition.fact,
      kind: granted.transition.kind,
      right: useRight.id,
      scope: useRight.scope,
      endCauses: useRight.endCauses,
    },
  };
}

function refusedSale(
  foundation: VillageFoundation,
  housing: VillageHousing,
  useRight: HousingRight,
): HousingError {
  return failureOf(
    transferHousingTitle(foundation, housing, {
      fact: factId(101),
      place: placeId(0),
      seller: residentId(0),
      buyer: residentId(4),
      effectiveAt: instant(SOLD_AT),
      endRights: [useRight.id],
    }),
  );
}

function completedSale(foundation: VillageFoundation, housing: VillageHousing) {
  return unwrap(
    transferHousingTitle(foundation, housing, {
      fact: factId(102),
      place: placeId(0),
      seller: residentId(0),
      buyer: residentId(4),
      effectiveAt: instant(SOLD_AT),
    }),
  );
}

function saleCase(foundation: VillageFoundation, housing: VillageHousing, useRight: HousingRight) {
  const refused = refusedSale(foundation, housing, useRight);
  const sold = completedSale(foundation, housing);
  const before = houseFields(foundation, sold.housing, 0, SOLD_AT - 1);
  const after = houseFields(foundation, sold.housing, 0, SOLD_AT);
  const stillActive = rightsAt(sold.housing, instant(SOLD_AT)).some(
    (right) => right.id === useRight.id,
  );
  return {
    housing: sold.housing,
    evidence: {
      refused: {
        code: refused.code,
        right: refused.right,
        chain: refused.chain,
      },
      ownerBefore: before.owner,
      ownerAfter: after.owner,
      occupantsAfter: after.occupants,
      cost: after.cost,
      capacity: after.capacity,
      useRightStillActive: stillActive,
      identityCount: foundation.identities.residents.length,
      transition: {
        kind: sold.transition.kind,
        cause: sold.transition.cause,
        effectiveAt: sold.transition.effectiveAt,
        created: sold.transition.created,
        ended: sold.transition.ended,
      },
    },
  };
}

function noticeCase(
  foundation: VillageFoundation,
  housing: VillageHousing,
  useRight: HousingRight,
) {
  const saleNotice = unwrap(
    recordHousingNotice(foundation, housing, {
      fact: factId(103),
      resident: residentId(3),
      subject: { kind: "TRANSITION", fact: factId(102) },
      learnedAt: instant(2000),
    }),
  );
  const clauseNotice = unwrap(
    recordHousingNotice(foundation, saleNotice.housing, {
      fact: factId(104),
      resident: residentId(3),
      subject: { kind: "RIGHT", right: useRight.id },
      learnedAt: instant(3000),
    }),
  );
  const notices = noticesOfResident(clauseNotice.housing, residentId(3));
  return {
    housing: clauseNotice.housing,
    evidence: {
      saleEffectiveAt: instant(SOLD_AT),
      notices: notices.map((notice) => ({
        fact: notice.fact,
        resident: notice.resident,
        subject: notice.subject,
        learnedAt: notice.learnedAt,
      })),
      rightsUnchanged: isDeepStrictEqual(clauseNotice.housing.rights, housing.rights),
      ownerAtEffective: houseFields(foundation, clauseNotice.housing, 0, SOLD_AT).owner,
      clauseActiveAtLearned: rightsAt(clauseNotice.housing, instant(3000)).some(
        (right) => right.id === useRight.id,
      ),
    },
  };
}

function refusedEviction(foundation: VillageFoundation, housing: VillageHousing): HousingError {
  return failureOf(
    evictResident(foundation, housing, {
      fact: factId(105),
      requester: residentId(5),
      resident: residentId(1),
      place: placeId(0),
      effectiveAt: instant(1500),
    }),
  );
}

function completedEviction(foundation: VillageFoundation, housing: VillageHousing) {
  return unwrap(
    evictResident(foundation, housing, {
      fact: factId(106),
      requester: residentId(4),
      resident: residentId(1),
      place: placeId(0),
      effectiveAt: instant(EVICTED_AT),
    }),
  );
}

function evictionSituationFields(foundation: VillageFoundation, housing: VillageHousing) {
  const situation = housingSituation(foundation, housing, residentId(1), instant(EVICTED_AT));
  if (situation === null) throw new Error("expected the evicted resident");
  return {
    housed: situation.housed,
    houses: situation.houses,
    rights: situation.rights.length,
    alternatives: situation.alternatives.map((alternative) => ({
      place: alternative.place,
      free: alternative.free,
      cost: alternative.cost,
      owner: alternative.owner,
    })),
  };
}

function evictionCase(foundation: VillageFoundation, housing: VillageHousing) {
  const refused = refusedEviction(foundation, housing);
  const occupiedAfterRefusal = rightsAt(housing, instant(1500)).some(
    (right) => right.kind === "OCCUPANCY" && right.holder === residentId(1),
  );
  const evicted = completedEviction(foundation, housing);
  return {
    housing: evicted.housing,
    evidence: {
      unauthorized: {
        code: refused.code,
        holder: refused.holder,
        resident: refused.resident,
        place: refused.place,
        chain: refused.chain,
      },
      occupiedAfterRefusal,
      authorized: {
        kind: evicted.transition.kind,
        cause: evicted.transition.cause,
        effectiveAt: evicted.transition.effectiveAt,
        ended: evicted.transition.ended,
        residents: evicted.transition.residents,
      },
      situation: evictionSituationFields(foundation, evicted.housing),
      identityCount: foundation.identities.residents.length,
    },
  };
}

function inviteForMove(foundation: VillageFoundation, housing: VillageHousing) {
  return unwrap(
    grantHousingRight(foundation, housing, {
      fact: factId(107),
      place: placeId(0),
      grantor: residentId(4),
      holder: residentId(5),
      kind: "USE",
      scope: "DWELLING",
      effectiveAt: instant(SOLD_AT),
      until: null,
      endCauses: ["CONTRACT_END", "VOLUNTARY_EXIT", "TERM_END"],
    }),
  );
}

function completedMove(foundation: VillageFoundation, housing: VillageHousing) {
  return unwrap(
    moveWithDependents(foundation, housing, {
      fact: factId(108),
      resident: residentId(5),
      dependents: [residentId(6)],
      to: placeId(0),
      effectiveAt: instant(MOVED_AT),
    }),
  );
}

function moveCase(foundation: VillageFoundation, housing: VillageHousing) {
  const invited = inviteForMove(foundation, housing);
  const moved = completedMove(foundation, invited.housing);
  const dependent = housingSituation(foundation, moved.housing, residentId(6), instant(MOVED_AT));
  if (dependent === null) throw new Error("expected the dependent resident");
  const house0 = houseFields(foundation, moved.housing, 0, MOVED_AT);
  const house1 = houseFields(foundation, moved.housing, 1, MOVED_AT);
  return {
    housing: moved.housing,
    evidence: {
      invitation: { fact: invited.transition.fact, created: invited.transition.created },
      move: {
        kind: moved.transition.kind,
        cause: moved.transition.cause,
        effectiveAt: moved.transition.effectiveAt,
        residents: moved.transition.residents,
        created: moved.transition.created,
        ended: moved.transition.ended,
      },
      house0Occupants: house0.occupants,
      house1Occupants: house1.occupants,
      dependent: {
        housed: dependent.housed,
        houses: dependent.houses,
        rights: dependent.rights.length,
      },
      identityCount: foundation.identities.residents.length,
    },
  };
}

function periodEvidence(housing: VillageHousing) {
  return {
    transitions: transitionsInPeriod(housing, instant(0), instant(3000)).map((transition) => ({
      fact: transition.fact,
      kind: transition.kind,
      effectiveAt: transition.effectiveAt,
      cause: transition.cause,
    })),
    occupancyOfResident1: occupancyTransitionsOf(housing, residentId(1)).map(
      (transition) => transition.fact,
    ),
    occupancyOfResident5: occupancyTransitionsOf(housing, residentId(5)).map(
      (transition) => transition.fact,
    ),
    rightsInPeriods: [
      rightsInPeriod(housing, instant(0), instant(1000)).length,
      rightsInPeriod(housing, instant(1000), instant(2000)).length,
      rightsInPeriod(housing, instant(2000), instant(2500)).length,
      rightsInPeriod(housing, instant(2500), instant(3000)).length,
    ],
  };
}

function finalEvidence(foundation: VillageFoundation, housing: VillageHousing) {
  const checked = checkVillageHousing(foundation, housing);
  const roundTrip = parseVillageHousing(JSON.parse(JSON.stringify(housing)) as unknown, foundation);
  return {
    checkOk: checked.ok,
    roundTrip: roundTrip.ok && isDeepStrictEqual(roundTrip.value, housing),
    rights: housing.rights.length,
    transitions: housing.transitions.length,
    notices: housing.notices.length,
    nextRight: housing.nextRight,
  };
}

/** Observed evidence of the domestic housing-rights cases. */
export function observeVillageHousing() {
  const foundation = loadFoundation();
  const opening = loadOpening();
  const opened = unwrap(createVillageHousing(foundation, opening));
  const granted = grantUseCase(foundation, opened);
  const sold = saleCase(foundation, granted.housing, granted.useRight);
  const noticed = noticeCase(foundation, sold.housing, granted.useRight);
  const evicted = evictionCase(foundation, noticed.housing);
  const moved = moveCase(foundation, evicted.housing);
  return {
    hashes: { initial: hashState(opened), final: hashState(moved.housing) },
    opening: openingEvidence(foundation, opened),
    invitation: granted.evidence,
    sale: sold.evidence,
    notices: noticed.evidence,
    eviction: evicted.evidence,
    move: moved.evidence,
    period: periodEvidence(moved.housing),
    final: finalEvidence(foundation, moved.housing),
  };
}

/* v8 ignore start -- @preserve: command entry point, run by node scripts/eval/village-housing.ts */
if (import.meta.main) {
  console.log(JSON.stringify(observeVillageHousing(), null, 2));
}
/* v8 ignore stop -- @preserve */
