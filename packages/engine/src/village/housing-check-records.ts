/**
 * Validation of housing transitions, notices and end references (ADR 0048,
 * LAR-05). A transition is a fact with an effective instant, ordered created
 * and ended rights, the affected residents and one cause; a notice only
 * records when a resident learned of a transition or a right.
 */
import type { VillageFoundation } from "./foundation-types.ts";
import {
  findHousingRight,
  housingFailure,
  housingPlaceExists,
  housingResidentExists,
  sortNumbers,
  strictlyIncreasing,
  validHousingInt,
} from "./housing-shared.ts";
import type {
  HousingError,
  HousingRight,
  HousingTransition,
  VillageHousing,
} from "./housing-types.ts";

function invalidTransition(fact: number, field = "transitions"): HousingError {
  return housingFailure("INVALID_HOUSING", {
    field,
    fact: fact as HousingTransition["fact"],
  });
}

function invalidTransitionRight(transition: HousingTransition, right: number): HousingError {
  return housingFailure("INVALID_HOUSING", {
    field: "transitions",
    fact: transition.fact,
    right: right as HousingRight["id"],
  });
}

function rightsOfIds(housing: VillageHousing, ids: readonly number[]): readonly HousingRight[] {
  return ids
    .map((id) => findHousingRight(housing, id as HousingRight["id"]))
    .filter((right): right is HousingRight => right !== undefined);
}

function sameIds(first: readonly number[], second: readonly number[]): boolean {
  return first.length === second.length && first.every((value, index) => value === second[index]);
}

function uniqueHolders(rights: readonly HousingRight[]): readonly number[] {
  return sortNumbers([...new Set(rights.map((right) => right.holder))]);
}

function transitionOrderFailure(transition: HousingTransition): HousingError | null {
  const sorted =
    strictlyIncreasing(transition.created) &&
    strictlyIncreasing(transition.ended) &&
    strictlyIncreasing(transition.residents);
  return sorted ? null : invalidTransition(transition.fact);
}

function transitionResidentFailure(
  foundation: VillageFoundation,
  transition: HousingTransition,
): HousingError | null {
  for (const resident of transition.residents) {
    if (!housingResidentExists(foundation, resident)) {
      return housingFailure("UNKNOWN_RESIDENT", { resident, fact: transition.fact });
    }
  }
  return null;
}

function transitionReferencesFailure(
  housing: VillageHousing,
  transition: HousingTransition,
): HousingError | null {
  for (const id of transition.created) {
    const right = findHousingRight(housing, id);
    if (right === undefined || right.from !== transition.effectiveAt) {
      return invalidTransitionRight(transition, id);
    }
  }
  for (const id of transition.ended) {
    const right = findHousingRight(housing, id);
    const ended =
      right !== undefined &&
      right.end !== null &&
      right.end.fact === transition.fact &&
      right.end.at === transition.effectiveAt &&
      right.end.cause === transition.cause;
    if (!ended) return invalidTransitionRight(transition, id);
  }
  return null;
}

function transitionDuplicateFailure(
  transition: HousingTransition,
  createdSeen: Set<number>,
  endedSeen: Set<number>,
): HousingError | null {
  for (const id of transition.created) {
    if (createdSeen.has(id)) return invalidTransitionRight(transition, id);
    createdSeen.add(id);
  }
  for (const id of transition.ended) {
    if (endedSeen.has(id)) return invalidTransitionRight(transition, id);
    endedSeen.add(id);
  }
  return null;
}

function allKinds(rights: readonly HousingRight[], kind: HousingRight["kind"]): boolean {
  return rights.every((right) => right.kind === kind);
}

function grantedRightsMatch(
  transition: HousingTransition,
  created: readonly HousingRight[],
): boolean {
  const kinds = created.every((right) => right.kind === "USE" || right.kind === "POSSESSION");
  return created.length > 0 && kinds && created.every((right) => right.place === transition.place);
}

function grantTransitionFailure(
  transition: HousingTransition,
  created: readonly HousingRight[],
): HousingError | null {
  if (transition.cause !== null || transition.ended.length !== 0) {
    return invalidTransition(transition.fact);
  }
  return grantedRightsMatch(transition, created) ? null : invalidTransition(transition.fact);
}

function transferRightsMatch(
  transition: HousingTransition,
  created: HousingRight,
  ended: readonly HousingRight[],
): boolean {
  const titles = ended.filter((right) => right.kind === "TITLE").length;
  const rights = ended.every(
    (right) => right.kind !== "OCCUPANCY" && right.place === transition.place,
  );
  return created.kind === "TITLE" && created.place === transition.place && titles === 1 && rights;
}

function transferTransitionFailure(
  transition: HousingTransition,
  created: readonly HousingRight[],
  ended: readonly HousingRight[],
): HousingError | null {
  if (transition.cause !== "TRANSFER" || ended.length === 0 || created.length !== 1) {
    return invalidTransition(transition.fact);
  }
  const only = created[0];
  if (only === undefined) return invalidTransition(transition.fact);
  return transferRightsMatch(transition, only, ended) ? null : invalidTransition(transition.fact);
}

function movePlaceMatch(
  transition: HousingTransition,
  created: readonly HousingRight[],
  ended: readonly HousingRight[],
): boolean {
  return (
    created.every((right) => right.place === transition.place) &&
    ended.every((right) => right.place !== transition.place)
  );
}

function moveRightsMatch(
  transition: HousingTransition,
  created: readonly HousingRight[],
  ended: readonly HousingRight[],
): boolean {
  return (
    created.length > 0 &&
    created.length === ended.length &&
    allKinds(created, "OCCUPANCY") &&
    allKinds(ended, "OCCUPANCY") &&
    movePlaceMatch(transition, created, ended) &&
    sameIds(uniqueHolders(created), uniqueHolders(ended))
  );
}

function moveTransitionFailure(
  transition: HousingTransition,
  created: readonly HousingRight[],
  ended: readonly HousingRight[],
): HousingError | null {
  if (transition.cause !== "VOLUNTARY_EXIT") return invalidTransition(transition.fact);
  return moveRightsMatch(transition, created, ended) ? null : invalidTransition(transition.fact);
}

function exitTransitionFailure(
  housing: VillageHousing,
  transition: HousingTransition,
): HousingError | null {
  const expected = transition.kind === "EXIT" ? "VOLUNTARY_EXIT" : "EVICTION";
  if (
    transition.cause !== expected ||
    transition.created.length !== 0 ||
    transition.ended.length !== 1
  ) {
    return invalidTransition(transition.fact);
  }
  const ended = rightsOfIds(housing, transition.ended);
  const only = ended[0];
  if (only === undefined) return invalidTransition(transition.fact);
  const valid = only.kind === "OCCUPANCY" && only.place === transition.place;
  return valid ? null : invalidTransition(transition.fact);
}

function birthTransitionFailure(
  transition: HousingTransition,
  created: readonly HousingRight[],
): HousingError | null {
  const right = created[0];
  const valid =
    transition.cause === null &&
    transition.ended.length === 0 &&
    created.length === 1 &&
    right?.kind === "OCCUPANCY" &&
    right.place === transition.place;
  return valid ? null : invalidTransition(transition.fact);
}

function transitionKindFailure(
  housing: VillageHousing,
  transition: HousingTransition,
): HousingError | null {
  const created = rightsOfIds(housing, transition.created);
  const ended = rightsOfIds(housing, transition.ended);
  if (transition.kind === "BIRTH") return birthTransitionFailure(transition, created);
  if (transition.kind === "GRANT") return grantTransitionFailure(transition, created);
  if (transition.kind === "TRANSFER") return transferTransitionFailure(transition, created, ended);
  if (transition.kind === "MOVE") return moveTransitionFailure(transition, created, ended);
  return exitTransitionFailure(housing, transition);
}

function transitionResidentsFailure(
  housing: VillageHousing,
  transition: HousingTransition,
): HousingError | null {
  const touched = [
    ...rightsOfIds(housing, transition.created),
    ...rightsOfIds(housing, transition.ended),
  ];
  return sameIds(uniqueHolders(touched), transition.residents)
    ? null
    : invalidTransition(transition.fact, "residents");
}

function transitionFailure(
  foundation: VillageFoundation,
  housing: VillageHousing,
  transition: HousingTransition,
  createdSeen: Set<number>,
  endedSeen: Set<number>,
): HousingError | null {
  if (!validHousingInt(transition.effectiveAt)) return invalidTransition(transition.fact);
  if (!housingPlaceExists(foundation, transition.place)) {
    return housingFailure("UNKNOWN_PLACE", { place: transition.place, fact: transition.fact });
  }
  const order = transitionOrderFailure(transition);
  if (order !== null) return order;
  const resident = transitionResidentFailure(foundation, transition);
  if (resident !== null) return resident;
  const references = transitionReferencesFailure(housing, transition);
  if (references !== null) return references;
  const duplicate = transitionDuplicateFailure(transition, createdSeen, endedSeen);
  if (duplicate !== null) return duplicate;
  const kind = transitionKindFailure(housing, transition);
  return kind ?? transitionResidentsFailure(housing, transition);
}

/** Checks transition facts, their right references and their kind/cause rules. */
export function checkHousingTransitions(
  foundation: VillageFoundation,
  housing: VillageHousing,
): HousingError | null {
  let previous = -1;
  const createdSeen = new Set<number>();
  const endedSeen = new Set<number>();
  for (const transition of housing.transitions) {
    if (!validHousingInt(transition.fact) || transition.fact <= previous) {
      return invalidTransition(transition.fact);
    }
    previous = transition.fact;
    const failure = transitionFailure(foundation, housing, transition, createdSeen, endedSeen);
    if (failure !== null) return failure;
  }
  return null;
}

function noticeSubjectFailure(
  housing: VillageHousing,
  subject: VillageHousing["notices"][number]["subject"],
): HousingError | null {
  if (subject.kind === "TRANSITION") {
    const exists = housing.transitions.some((transition) => transition.fact === subject.fact);
    return exists ? null : housingFailure("UNKNOWN_TRANSITION", { fact: subject.fact });
  }
  return findHousingRight(housing, subject.right) === undefined
    ? housingFailure("UNKNOWN_RIGHT", { right: subject.right })
    : null;
}

function noticeOrderFailure(
  notice: VillageHousing["notices"][number],
  previous: number,
  transitionFacts: ReadonlySet<number>,
): HousingError | null {
  if (
    !validHousingInt(notice.fact) ||
    notice.fact <= previous ||
    transitionFacts.has(notice.fact) ||
    !validHousingInt(notice.learnedAt)
  ) {
    return invalidTransition(notice.fact, "notices");
  }
  return null;
}

/** Checks knowledge notices: unique facts, existing residents and subjects. */
export function checkHousingNotices(
  foundation: VillageFoundation,
  housing: VillageHousing,
): HousingError | null {
  let previous = -1;
  const transitionFacts = new Set(housing.transitions.map((transition) => transition.fact));
  for (const notice of housing.notices) {
    const order = noticeOrderFailure(notice, previous, transitionFacts);
    if (order !== null) return order;
    previous = notice.fact;
    if (!housingResidentExists(foundation, notice.resident)) {
      return housingFailure("UNKNOWN_RESIDENT", { resident: notice.resident, fact: notice.fact });
    }
    const subject = noticeSubjectFailure(housing, notice.subject);
    if (subject !== null) return subject;
  }
  return null;
}

/** Every recorded end must point to the transition that ended the right. */
export function checkHousingEndReferences(housing: VillageHousing): HousingError | null {
  for (const right of housing.rights) {
    const end = right.end;
    if (end === null) continue;
    const transition = housing.transitions.find((candidate) => candidate.fact === end.fact);
    const valid =
      transition !== undefined &&
      transition.ended.includes(right.id) &&
      transition.effectiveAt === end.at &&
      transition.cause === end.cause;
    if (!valid) {
      return housingFailure("INVALID_RIGHT", { right: right.id, field: "end" });
    }
  }
  return null;
}
