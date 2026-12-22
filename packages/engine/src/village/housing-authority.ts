/**
 * Replay authority against the rights in force immediately before each fact
 * (ADR 0048). A later correction must not invalidate a previously accepted act.
 * The shape, references and foundation prefix have already been checked.
 */
import { itemAt } from "../domain/lookup.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import { housingFailure, housingResidentExists } from "./housing-shared.ts";
import type {
  HousingError,
  HousingErrorCode,
  HousingRight,
  HousingTransition,
  VillageHousing,
} from "./housing-types.ts";

interface BeforeFact {
  readonly change: HousingTransition;
  readonly target: readonly HousingRight[];
  readonly ended: readonly HousingRight[];
  readonly created: readonly HousingRight[];
}

function moveGroup(foundation: VillageFoundation, before: BeforeFact): boolean {
  const { change, ended, created } = before;
  if (foundation.places[change.place]?.kind !== "HOME") return false;
  if (!change.residents.includes(change.actor)) return false;
  if (new Set(ended.map((right) => right.place)).size !== 1) return false;
  if (created.length !== change.residents.length) return false;
  return change.residents.every(
    (resident) =>
      resident === change.actor ||
      foundation.kinship.some((bond) => bond.parent === change.actor && bond.child === resident),
  );
}

function invited({ change, target }: BeforeFact): boolean {
  return target.some((right) =>
    right.kind === "TITLE"
      ? change.residents.includes(right.holder)
      : right.kind === "USE" && right.scope === "DWELLING" && right.holder === change.actor,
  );
}

const REFUSAL: Record<HousingTransition["kind"], HousingErrorCode> = {
  GRANT: "TITLE_REQUIRED",
  TRANSFER: "TRANSFER_NOT_AUTHORIZED",
  EVICTION: "EVICTION_NOT_AUTHORIZED",
  EXIT: "INVALID_HOUSING",
  MOVE: "MOVE_NOT_AUTHORIZED",
  BIRTH: "INVALID_HOUSING",
};

function ownerActs({ change, target, created }: BeforeFact): boolean {
  const owner = target.find((right) => right.kind === "TITLE");
  if (owner?.holder !== change.actor) return false;
  if (change.kind === "EVICTION") return true;
  if (change.kind === "TRANSFER" && !change.ended.includes(owner.id)) return false;
  return created.length === 1 && created[0]?.holder !== change.actor;
}

// A dated newborn right must cite that exact creation fact. Only a current
// occupant of the registered household can sponsor its initial occupancy.
function newbornOf(foundation: VillageFoundation, { change, target }: BeforeFact): boolean {
  const id = change.residents[0];
  if (id === undefined || id === change.actor) return false;
  const person = foundation.identities.residents[id];
  if (person?.createdBy !== change.fact || person.bornAt !== change.effectiveAt) return false;
  if (person.family === null || foundation.households[person.family]?.home !== change.place)
    return false;
  return target.some((row) => row.kind === "OCCUPANCY" && row.holder === change.actor);
}

function authorized(foundation: VillageFoundation, before: BeforeFact): boolean {
  const { change } = before;
  if (change.kind === "BIRTH") return newbornOf(foundation, before);
  if (change.kind === "EXIT") return change.residents[0] === change.actor;
  if (change.kind === "MOVE") return moveGroup(foundation, before) && invited(before);
  return ownerActs(before);
}

function checkFact(
  foundation: VillageFoundation,
  housing: VillageHousing,
  change: HousingTransition,
  active: Set<number>,
): HousingError | null {
  const { fact, place, actor, effectiveAt } = change;
  if (!housingResidentExists(foundation, actor)) {
    return housingFailure("UNKNOWN_RESIDENT", { resident: actor, fact });
  }
  const live = housing.rights.filter(
    (right) => active.has(right.id) && (right.until === null || right.until > effectiveAt),
  );
  const ended = live.filter((right) => change.ended.includes(right.id));
  if (ended.length !== change.ended.length) {
    return housingFailure("INVALID_HOUSING", { fact, field: "ended" });
  }
  const target = live.filter((right) => right.place === place);
  const created = change.created.map((id) => itemAt(housing.rights, id));
  if (!authorized(foundation, { change, target, ended, created })) {
    const code = REFUSAL[change.kind];
    return housingFailure(code, { fact, place, chain: target.map((right) => right.id) });
  }
  for (const id of change.ended) active.delete(id);
  for (const id of change.created) active.add(id);
  return null;
}

/** Replay in effective time, breaking ties by fact id, without changing the archive. */
export function checkHousingAuthority(
  foundation: VillageFoundation,
  housing: VillageHousing,
  initial: number,
): HousingError | null {
  const active = new Set<number>(housing.rights.slice(0, initial).map((right) => right.id));
  const changes = [...housing.transitions].sort(
    (a, b) => a.effectiveAt - b.effectiveAt || a.fact - b.fact,
  );
  for (const change of changes) {
    const failure = checkFact(foundation, housing, change, active);
    if (failure !== null) return failure;
  }
  return null;
}
