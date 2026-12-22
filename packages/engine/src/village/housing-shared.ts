/**
 * Small shared helpers of the housing-rights contract (ADR 0048, LAR-05):
 * typed failures, active-right reads, the rights chain and canonical order.
 * Ordering never depends on insertion order: rights are ordered by id and the
 * chain by kind (title, use, possession, occupancy) and id.
 */
import { compareIds } from "../domain/ids.ts";
import type { Instant } from "./calendar.ts";
import { placeExists, residentExists } from "./foundation-shared.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";
import {
  HOUSING_END_CAUSES,
  HOUSING_RIGHT_KINDS,
  type HousingEndCause,
  type HousingError,
  type HousingErrorCode,
  type HousingNotice,
  type HousingRight,
  type HousingRightId,
  type HousingRightKind,
  type HousingTransition,
  type VillageHousing,
} from "./housing-types.ts";

/** Builds an expected housing failure without repeating the code field. */
export function housingFailure(
  code: HousingErrorCode,
  details: Omit<HousingError, "code"> = {},
): HousingError {
  return { code, ...details };
}

/** Whether a value is a valid housing integer (safe integer ≥ 0). */
export function validHousingInt(value: number): boolean {
  return Number.isSafeInteger(value) && value >= 0;
}

/** Whether the foundation contains the resident id. */
export function housingResidentExists(
  foundation: VillageFoundation,
  resident: ResidentId,
): boolean {
  return residentExists(foundation, resident);
}

/** Whether the foundation contains the place id. */
export function housingPlaceExists(foundation: VillageFoundation, place: VillagePlaceId): boolean {
  return placeExists(foundation, place);
}

/** The right with the given id, or undefined. */
export function findHousingRight(
  housing: VillageHousing,
  right: HousingRightId,
): HousingRight | undefined {
  return housing.rights.find((candidate) => candidate.id === right);
}

/** Effective end of a right: its recorded end or its contracted term, whichever is first. */
export function rightEndAt(right: HousingRight): Instant | null {
  if (right.end !== null && right.until !== null) {
    return right.end.at <= right.until ? right.end.at : right.until;
  }
  if (right.end !== null) return right.end.at;
  return right.until;
}

/** Whether a right is active at an instant; ends are exclusive. */
export function rightActiveAt(right: HousingRight, at: Instant): boolean {
  if (right.from > at) return false;
  if (right.until !== null && at >= right.until) return false;
  return right.end === null || at < right.end.at;
}

/** Whether two rights have overlapping active intervals. */
export function rightsOverlap(first: HousingRight, second: HousingRight): boolean {
  const firstEnd = rightEndAt(first);
  const secondEnd = rightEndAt(second);
  if (firstEnd !== null && firstEnd <= second.from) return false;
  if (secondEnd !== null && secondEnd <= first.from) return false;
  return true;
}

/** Active rights at an instant, sorted by id. */
export function activeHousingRights(housing: VillageHousing, at: Instant): readonly HousingRight[] {
  return housing.rights.filter((right) => rightActiveAt(right, at));
}

/** Active rights at one place and instant, sorted by id. */
export function activeRightsAtPlace(
  housing: VillageHousing,
  place: VillagePlaceId,
  at: Instant,
): readonly HousingRight[] {
  return housing.rights.filter((right) => right.place === place && rightActiveAt(right, at));
}

function kindOrder(kind: HousingRightKind): number {
  return HOUSING_RIGHT_KINDS.indexOf(kind);
}

function compareChainRights(first: HousingRight, second: HousingRight): number {
  const kind = kindOrder(first.kind) - kindOrder(second.kind);
  return kind === 0 ? compareIds(first.id, second.id) : kind;
}

/** Rights sorted as the chain title → use → possession → occupancy. */
export function sortRightsForChain(rights: readonly HousingRight[]): readonly HousingRight[] {
  return [...rights].sort(compareChainRights);
}

/** The rights chain of a place at an instant, as ordered right ids. */
export function rightsChainAt(
  housing: VillageHousing,
  place: VillagePlaceId,
  at: Instant,
): readonly HousingRightId[] {
  return sortRightsForChain(activeRightsAtPlace(housing, place, at)).map((right) => right.id);
}

/** The ordered, deduplicated chain of an explicit set of rights. */
export function chainIdsOf(rights: readonly HousingRight[]): readonly HousingRightId[] {
  const unique = new Map<HousingRightId, HousingRight>();
  for (const right of rights) {
    if (!unique.has(right.id)) unique.set(right.id, right);
  }
  return sortRightsForChain([...unique.values()]).map((right) => right.id);
}

/** Whether a fact id is already used by a transition or a notice. */
export function factInUse(housing: VillageHousing, fact: VillageFactId): boolean {
  return (
    housing.transitions.some((transition) => transition.fact === fact) ||
    housing.notices.some((notice) => notice.fact === fact)
  );
}

/** Ascending numeric order without repetition checks. */
export function sortNumbers<T extends number>(values: readonly T[]): readonly T[] {
  return [...values].sort(compareIds);
}

/** End causes in the canonical vocabulary order. */
export function sortEndCauses(causes: readonly HousingEndCause[]): readonly HousingEndCause[] {
  return [...causes].sort(
    (first, second) => HOUSING_END_CAUSES.indexOf(first) - HOUSING_END_CAUSES.indexOf(second),
  );
}

/** Whether a list is strictly increasing. */
export function strictlyIncreasing(values: readonly number[]): boolean {
  for (let index = 1; index < values.length; index += 1) {
    const current = values[index];
    const previous = values[index - 1];
    if (current !== undefined && previous !== undefined && current <= previous) return false;
  }
  return true;
}

/** Inserts a transition keeping the list ordered by fact id. */
export function insertTransition(
  transitions: readonly HousingTransition[],
  transition: HousingTransition,
): readonly HousingTransition[] {
  return [...transitions, transition].sort((first, second) => compareIds(first.fact, second.fact));
}

/** Inserts a notice keeping the list ordered by fact id. */
export function insertNotice(
  notices: readonly HousingNotice[],
  notice: HousingNotice,
): readonly HousingNotice[] {
  return [...notices, notice].sort((first, second) => compareIds(first.fact, second.fact));
}
