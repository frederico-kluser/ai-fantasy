/**
 * Synthetic housing helpers for LAR-05 tests. Every fact id, instant, cost and
 * right is synthetic; no clock, randomness, file or model is used. The fixture
 * mirrors the two-family foundation under eval/village/foundation.
 */
import type { Result } from "../../src/domain/result.ts";
import { instant, value } from "./village.ts";
import { baseFoundation, factId, placeId, residentId } from "./village-foundation.ts";
import {
  HOUSING_FORMAT_VERSION,
  createVillageHousing,
  grantHousingRight,
  rightsAt,
  type HousingChange,
  type HousingEndCause,
  type HousingError,
  type HousingEvictionRequest,
  type HousingExitRequest,
  type HousingGrantRequest,
  type HousingMoveRequest,
  type HousingNoticeRequest,
  type HousingRight,
  type HousingRightId,
  type HousingRightKind,
  type HousingScope,
  type HousingTitleTransferRequest,
  type VillageHousing,
  type VillageHousingOpening,
} from "../../src/village/housing.ts";
import type { VillageFoundation } from "../../src/village/foundation.ts";

const DEFAULT_USE_END_CAUSES: readonly HousingEndCause[] = [
  "CONTRACT_END",
  "VOLUNTARY_EXIT",
  "TERM_END",
];

/** Costs declared by the domestic housing opening, ordered by place. */
export function housingOpening(): VillageHousingOpening {
  return {
    formatVersion: HOUSING_FORMAT_VERSION,
    costs: [
      { place: placeId(0), amount: 600 },
      { place: placeId(1), amount: 900 },
      { place: placeId(2), amount: 400 },
    ],
  };
}

/** Opens the housing registry over the given foundation. */
export function baseHousing(foundation: VillageFoundation = baseFoundation()): VillageHousing {
  return value(createVillageHousing(foundation, housingOpening()));
}

/** Returns the typed failure of a housing result; success is a broken fixture. */
export function failure<T>(result: Result<T, HousingError>): HousingError {
  if (result.ok) throw new Error("expected a housing failure");
  return result.error;
}

function untilOf(until: number | null | undefined): HousingRight["until"] {
  return until === undefined || until === null ? null : instant(until);
}

/** Request of one use or possession grant. */
export function houseGrant(options: {
  readonly fact?: number;
  readonly place?: number;
  readonly grantor?: number;
  readonly holder?: number;
  readonly kind?: "USE" | "POSSESSION";
  readonly scope?: HousingScope;
  readonly from?: number;
  readonly until?: number | null;
  readonly endCauses?: readonly HousingEndCause[];
}): HousingGrantRequest {
  const kind = options.kind ?? "USE";
  return {
    fact: factId(options.fact ?? 100),
    place: placeId(options.place ?? 0),
    grantor: residentId(options.grantor ?? 0),
    holder: residentId(options.holder ?? 3),
    kind,
    scope: options.scope ?? (kind === "POSSESSION" ? "CUSTODY" : "DWELLING"),
    effectiveAt: instant(options.from ?? 0),
    until: untilOf(options.until),
    endCauses: options.endCauses ?? DEFAULT_USE_END_CAUSES,
  };
}

/** Request of one title transfer. */
export function titleTransfer(options: {
  readonly fact?: number;
  readonly place?: number;
  readonly seller?: number;
  readonly buyer?: number;
  readonly at?: number;
  readonly endRights?: readonly HousingRightId[];
}): HousingTitleTransferRequest {
  return {
    fact: factId(options.fact ?? 100),
    place: placeId(options.place ?? 0),
    seller: residentId(options.seller ?? 0),
    buyer: residentId(options.buyer ?? 4),
    effectiveAt: instant(options.at ?? 1000),
    ...(options.endRights === undefined ? {} : { endRights: options.endRights }),
  };
}

/** Request of one move with explicit dependents. */
export function houseMove(options: {
  readonly fact?: number;
  readonly resident?: number;
  readonly dependents?: readonly number[];
  readonly to?: number;
  readonly at?: number;
}): HousingMoveRequest {
  return {
    fact: factId(options.fact ?? 100),
    resident: residentId(options.resident ?? 0),
    dependents: (options.dependents ?? []).map(residentId),
    to: placeId(options.to ?? 1),
    effectiveAt: instant(options.at ?? 1000),
  };
}

/** Request of one voluntary exit. */
export function houseExit(options: {
  readonly fact?: number;
  readonly resident?: number;
  readonly at?: number;
}): HousingExitRequest {
  return {
    fact: factId(options.fact ?? 100),
    resident: residentId(options.resident ?? 1),
    effectiveAt: instant(options.at ?? 500),
  };
}

/** Request of one eviction. */
export function houseEviction(options: {
  readonly fact?: number;
  readonly requester?: number;
  readonly resident?: number;
  readonly place?: number;
  readonly at?: number;
}): HousingEvictionRequest {
  return {
    fact: factId(options.fact ?? 100),
    requester: residentId(options.requester ?? 0),
    resident: residentId(options.resident ?? 1),
    place: placeId(options.place ?? 0),
    effectiveAt: instant(options.at ?? 500),
  };
}

/** Request of one knowledge notice about a transition or a right. */
export function houseNotice(options: {
  readonly fact?: number;
  readonly resident?: number;
  readonly transition?: number;
  readonly right?: HousingRightId;
  readonly learnedAt?: number;
}): HousingNoticeRequest {
  const subject =
    options.right === undefined
      ? ({ kind: "TRANSITION", fact: factId(options.transition ?? 101) } as const)
      : ({ kind: "RIGHT", right: options.right } as const);
  return {
    fact: factId(options.fact ?? 102),
    resident: residentId(options.resident ?? 3),
    subject,
    learnedAt: instant(options.learnedAt ?? 2000),
  };
}

/** The active right of one holder and kind at an instant; absence is a broken fixture. */
export function activeRight(
  housing: VillageHousing,
  holder: number,
  kind: HousingRightKind,
  at: number,
): HousingRight {
  const right = rightsAt(housing, instant(at)).find(
    (candidate) => candidate.holder === residentId(holder) && candidate.kind === kind,
  );
  if (right === undefined) throw new Error(`no active ${kind} right for resident ${holder}`);
  return right;
}

/** A malformed state with a second title overlapping the first on house 0. */
export function overlappingTitleHousing(
  foundation: VillageFoundation = baseFoundation(),
): VillageHousing {
  const housing = baseHousing(foundation);
  const extra: HousingRight = {
    id: housing.nextRight as HousingRightId,
    kind: "TITLE",
    holder: residentId(4),
    place: placeId(0),
    scope: "WHOLE",
    from: instant(0),
    until: null,
    transfer: "HOLDER",
    endCauses: ["TRANSFER"],
    end: null,
  };
  return {
    ...housing,
    rights: [...housing.rights, extra],
    nextRight: housing.nextRight + 1,
  };
}

/** Applies one grant and returns the change; a refusal is a broken fixture. */
export function grantOk(
  foundation: VillageFoundation,
  housing: VillageHousing,
  options: Parameters<typeof houseGrant>[0],
): HousingChange {
  return value(grantHousingRight(foundation, housing, houseGrant(options)));
}
