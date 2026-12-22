/**
 * Housing rights operations under the title holder (ADR 0048, LAR-05):
 * invitations as use or possession rights, title transfers that preserve every
 * still-valid right, and knowledge notices kept apart from validity. A sale
 * preserves occupancy. Other rights may end only by a contractual clause.
 */
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import { endHousingRight, housingChange } from "./housing-change.ts";
import { checkVillageHousing } from "./housing-check.ts";
import {
  activeRightsAtPlace,
  chainIdsOf,
  factInUse,
  findHousingRight,
  housingFailure,
  housingPlaceExists,
  housingResidentExists,
  rightActiveAt,
  rightEndAt,
  rightsChainAt,
  sortEndCauses,
  sortNumbers,
  validHousingInt,
} from "./housing-shared.ts";
import {
  type HousingChange,
  type HousingEndCause,
  type HousingError,
  type HousingGrantRequest,
  type HousingNotice,
  type HousingNoticeChange,
  type HousingNoticeRequest,
  type HousingRight,
  type HousingRightId,
  type HousingScope,
  type HousingTitleTransferRequest,
  type HousingTransition,
  type VillageHousing,
} from "./housing-types.ts";

const GRANT_END_CAUSES: readonly HousingEndCause[] = [
  "TRANSFER",
  "CONTRACT_END",
  "VOLUNTARY_EXIT",
  "TERM_END",
];

function grantScopeValid(kind: "USE" | "POSSESSION", scope: HousingScope): boolean {
  if (kind === "POSSESSION") return scope === "CUSTODY";
  return scope === "DWELLING" || scope === "WORK";
}

function grantIdentityFailure(
  foundation: VillageFoundation,
  request: HousingGrantRequest,
): HousingError | null {
  if (!validHousingInt(request.fact)) {
    return housingFailure("INVALID_INPUT", { field: "fact", fact: request.fact });
  }
  if (!housingPlaceExists(foundation, request.place)) {
    return housingFailure("UNKNOWN_PLACE", { place: request.place });
  }
  if (!housingResidentExists(foundation, request.grantor)) {
    return housingFailure("UNKNOWN_RESIDENT", { resident: request.grantor });
  }
  if (!housingResidentExists(foundation, request.holder)) {
    return housingFailure("UNKNOWN_RESIDENT", { resident: request.holder });
  }
  if (request.grantor === request.holder) {
    return housingFailure("INVALID_INPUT", { field: "holder", holder: request.holder });
  }
  return null;
}

function grantPeriodFailure(request: HousingGrantRequest): HousingError | null {
  if (!validHousingInt(request.effectiveAt)) {
    return housingFailure("INVALID_INPUT", { field: "effectiveAt" });
  }
  if (
    request.until !== null &&
    (!validHousingInt(request.until) || request.until <= request.effectiveAt)
  ) {
    return housingFailure("INVALID_INPUT", { field: "until" });
  }
  if (request.until !== null && !request.endCauses.includes("TERM_END")) {
    return housingFailure("INVALID_INPUT", { field: "until" });
  }
  if (!grantScopeValid(request.kind, request.scope)) {
    return housingFailure("INVALID_INPUT", { field: "scope" });
  }
  return null;
}

function grantCausesFailure(causes: readonly HousingEndCause[]): HousingError | null {
  if (causes.length === 0) {
    return housingFailure("INVALID_INPUT", { field: "endCauses" });
  }
  if (new Set(causes).size !== causes.length) {
    return housingFailure("INVALID_INPUT", { field: "endCauses" });
  }
  if (!causes.every((cause) => GRANT_END_CAUSES.includes(cause))) {
    return housingFailure("INVALID_INPUT", { field: "endCauses" });
  }
  return null;
}

function applyGrant(
  foundation: VillageFoundation,
  housing: VillageHousing,
  request: HousingGrantRequest,
): Result<HousingChange, HousingError> {
  const right: HousingRight = {
    id: housing.nextRight as HousingRightId,
    kind: request.kind,
    holder: request.holder,
    place: request.place,
    scope: request.scope,
    from: request.effectiveAt,
    until: request.until,
    transfer: "NONE",
    endCauses: sortEndCauses(request.endCauses),
    end: null,
  };
  const transition: HousingTransition = {
    fact: request.fact,
    actor: request.grantor,
    kind: "GRANT",
    place: request.place,
    effectiveAt: request.effectiveAt,
    created: [right.id],
    ended: [],
    residents: [request.holder],
    cause: null,
  };
  return housingChange(
    foundation,
    housing,
    [...housing.rights, right],
    transition,
    housing.nextRight + 1,
  );
}

/**
 * Grants a use or possession right to a resident at a place. Only the active
 * title holder may grant; the right's allowed end causes come from a non-empty
 * contract subset and its transfer authorization is always NONE.
 */
export function grantHousingRight(
  foundation: VillageFoundation,
  housing: VillageHousing,
  request: HousingGrantRequest,
): Result<HousingChange, HousingError> {
  const current = checkVillageHousing(foundation, housing);
  if (!current.ok) return current;
  const failure =
    grantIdentityFailure(foundation, request) ??
    grantPeriodFailure(request) ??
    grantCausesFailure(request.endCauses);
  if (failure !== null) return err(failure);
  if (factInUse(housing, request.fact)) {
    return err(housingFailure("FACT_EXISTS", { fact: request.fact }));
  }
  const chain = rightsChainAt(housing, request.place, request.effectiveAt);
  const title = activeRightsAtPlace(housing, request.place, request.effectiveAt).find(
    (right) => right.kind === "TITLE" && right.holder === request.grantor,
  );
  if (title === undefined) {
    return err(
      housingFailure("TITLE_REQUIRED", {
        holder: request.grantor,
        place: request.place,
        chain,
      }),
    );
  }
  return applyGrant(foundation, housing, request);
}

function endRightsShapeFailure(ids: readonly HousingRightId[]): HousingError | null {
  if (new Set(ids).size !== ids.length) {
    return housingFailure("INVALID_INPUT", { field: "endRights" });
  }
  return null;
}

function transferInputFailure(
  foundation: VillageFoundation,
  request: HousingTitleTransferRequest,
): HousingError | null {
  if (!validHousingInt(request.fact)) {
    return housingFailure("INVALID_INPUT", { field: "fact", fact: request.fact });
  }
  if (!housingPlaceExists(foundation, request.place)) {
    return housingFailure("UNKNOWN_PLACE", { place: request.place });
  }
  if (!housingResidentExists(foundation, request.seller)) {
    return housingFailure("UNKNOWN_RESIDENT", { resident: request.seller });
  }
  if (!housingResidentExists(foundation, request.buyer)) {
    return housingFailure("UNKNOWN_RESIDENT", { resident: request.buyer });
  }
  if (request.seller === request.buyer) {
    return housingFailure("INVALID_INPUT", { field: "buyer", holder: request.buyer });
  }
  if (!validHousingInt(request.effectiveAt)) {
    return housingFailure("INVALID_INPUT", { field: "effectiveAt" });
  }
  return endRightsShapeFailure(request.endRights ?? []);
}

function endingRightFailure(
  housing: VillageHousing,
  request: HousingTitleTransferRequest,
  title: HousingRight,
  id: HousingRightId,
  chain: readonly HousingRight["id"][],
): HousingError | null {
  const place = request.place;
  if (id === title.id) return housingFailure("INVALID_INPUT", { field: "endRights", right: id });
  const right = findHousingRight(housing, id);
  if (right === undefined) return housingFailure("UNKNOWN_RIGHT", { right: id });
  if (right.place !== place) {
    return housingFailure("INVALID_INPUT", { field: "endRights", right: id, place });
  }
  if (!rightActiveAt(right, request.effectiveAt)) {
    return housingFailure("RIGHT_NOT_ENDABLE", { right: id, holder: right.holder, place, chain });
  }
  if (right.kind === "OCCUPANCY") {
    return housingFailure("RESIDENT_ERASED", {
      right: id,
      holder: right.holder,
      place,
      chain,
    });
  }
  if (right.kind === "TITLE") return housingFailure("TITLE_CONFLICT", { right: id, place, chain });
  if (!right.endCauses.includes("TRANSFER")) {
    return housingFailure("RIGHT_NOT_ENDABLE", { right: id, holder: right.holder, place, chain });
  }
  return null;
}

function endingRequestFailure(
  housing: VillageHousing,
  request: HousingTitleTransferRequest,
  title: HousingRight,
  ids: readonly HousingRightId[],
): HousingError | null {
  const chain = rightsChainAt(housing, request.place, request.effectiveAt);
  for (const id of ids) {
    const failure = endingRightFailure(housing, request, title, id, chain);
    if (failure !== null) return failure;
  }
  return null;
}

function titleConflictFailure(
  housing: VillageHousing,
  place: HousingTitleTransferRequest["place"],
  effectiveAt: Instant,
  title: HousingRight,
): HousingError | null {
  const conflicts = housing.rights.filter((right) => {
    if (right.kind !== "TITLE" || right.place !== place || right.id === title.id) return false;
    const end = rightEndAt(right);
    return end === null || end > effectiveAt;
  });
  if (conflicts.length === 0) return null;
  const active = activeRightsAtPlace(housing, place, effectiveAt);
  const chain = chainIdsOf([...active, ...conflicts]);
  return housingFailure("TITLE_CONFLICT", { right: itemAt(conflicts, 0).id, place, chain });
}

function buyerTitleRight(id: HousingRightId, request: HousingTitleTransferRequest): HousingRight {
  return {
    id,
    kind: "TITLE",
    holder: request.buyer,
    place: request.place,
    scope: "WHOLE",
    from: request.effectiveAt,
    until: null,
    transfer: "HOLDER",
    endCauses: ["TRANSFER"],
    end: null,
  };
}

function applyTransfer(
  foundation: VillageFoundation,
  housing: VillageHousing,
  request: HousingTitleTransferRequest,
  title: HousingRight,
  endRights: readonly HousingRightId[],
): Result<HousingChange, HousingError> {
  const buyerTitle = buyerTitleRight(housing.nextRight as HousingRightId, request);
  const ended = sortNumbers([...endRights, title.id]);
  const modified = housing.rights.map((right) =>
    right.id === title.id || endRights.includes(right.id)
      ? endHousingRight(right, request.fact, "TRANSFER", request.effectiveAt)
      : right,
  );
  const residents = sortNumbers([
    ...new Set([
      ...modified.filter((right) => right.end?.fact === request.fact).map((right) => right.holder),
      request.buyer,
    ]),
  ]);
  const transition: HousingTransition = {
    fact: request.fact,
    actor: request.seller,
    kind: "TRANSFER",
    place: request.place,
    effectiveAt: request.effectiveAt,
    created: [buyerTitle.id],
    ended,
    residents,
    cause: "TRANSFER",
  };
  return housingChange(
    foundation,
    housing,
    [...modified, buyerTitle],
    transition,
    housing.nextRight + 1,
  );
}

/**
 * Transfers the active title of a place from its holder to a buyer. Seller and
 * buyer must exist and differ; requested end rights must be active, at the
 * place, contractual for TRANSFER and never occupancy. A conflicting future
 * title is refused with TITLE_CONFLICT before any effect.
 */
export function transferHousingTitle(
  foundation: VillageFoundation,
  housing: VillageHousing,
  request: HousingTitleTransferRequest,
): Result<HousingChange, HousingError> {
  const current = checkVillageHousing(foundation, housing);
  if (!current.ok) return current;
  const failure = transferInputFailure(foundation, request);
  if (failure !== null) return err(failure);
  if (factInUse(housing, request.fact)) {
    return err(housingFailure("FACT_EXISTS", { fact: request.fact }));
  }
  const chain = rightsChainAt(housing, request.place, request.effectiveAt);
  const title = activeRightsAtPlace(housing, request.place, request.effectiveAt).find(
    (right) => right.kind === "TITLE" && right.holder === request.seller,
  );
  if (title === undefined || title.transfer !== "HOLDER") {
    return err(
      housingFailure("TRANSFER_NOT_AUTHORIZED", {
        holder: request.seller,
        place: request.place,
        chain,
      }),
    );
  }
  const endRights = sortNumbers(request.endRights ?? []);
  const endingFailure = endingRequestFailure(housing, request, title, endRights);
  if (endingFailure !== null) return err(endingFailure);
  const conflict = titleConflictFailure(housing, request.place, request.effectiveAt, title);
  if (conflict !== null) return err(conflict);
  return applyTransfer(foundation, housing, request, title, endRights);
}

function noticeInputFailure(
  foundation: VillageFoundation,
  housing: VillageHousing,
  request: HousingNoticeRequest,
): HousingError | null {
  if (!validHousingInt(request.fact)) {
    return housingFailure("INVALID_INPUT", { field: "fact", fact: request.fact });
  }
  if (!validHousingInt(request.learnedAt)) {
    return housingFailure("INVALID_INPUT", { field: "learnedAt" });
  }
  if (!housingResidentExists(foundation, request.resident)) {
    return housingFailure("UNKNOWN_RESIDENT", { resident: request.resident });
  }
  if (factInUse(housing, request.fact)) {
    return housingFailure("FACT_EXISTS", { fact: request.fact });
  }
  const subject = request.subject;
  if (subject.kind === "TRANSITION") {
    const exists = housing.transitions.some((transition) => transition.fact === subject.fact);
    return exists ? null : housingFailure("UNKNOWN_TRANSITION", { fact: subject.fact });
  }
  return findHousingRight(housing, subject.right) === undefined
    ? housingFailure("UNKNOWN_RIGHT", { right: subject.right })
    : null;
}

/**
 * Records when one resident learned of a transition or a right. The notice
 * never changes a validity date or an effective date; it only adds knowledge.
 */
export function recordHousingNotice(
  foundation: VillageFoundation,
  housing: VillageHousing,
  request: HousingNoticeRequest,
): Result<HousingNoticeChange, HousingError> {
  const current = checkVillageHousing(foundation, housing);
  if (!current.ok) return current;
  const failure = noticeInputFailure(foundation, housing, request);
  if (failure !== null) return err(failure);
  const notice: HousingNotice = {
    fact: request.fact,
    resident: request.resident,
    subject: request.subject,
    learnedAt: request.learnedAt,
  };
  const candidate: VillageHousing = {
    ...housing,
    notices: [...housing.notices, notice].sort((first, second) => first.fact - second.fact),
  };
  const checked = checkVillageHousing(foundation, candidate);
  return checked.ok ? ok({ housing: checked.value, notice }) : checked;
}
