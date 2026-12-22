/** Atomic enrollment of a new resident into the four existing books (VID-05). */
import { err, ok } from "../domain/result.ts";
import { admitChild, homeOf } from "./birth-household.ts";
import type { BirthOpportunity } from "./birth-schema.ts";
import { assignCare } from "./birth-support.ts";
import type { BirthResult, VillageBirthEvent, VillageBirthState } from "./birth-types.ts";
import { compareBonds } from "./family-graph.ts";
import { createVillageFamily, parseVillageFamily } from "./family.ts";
import { checkVillageFoundation } from "./foundation-check.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import { allocateVillageFact, registerResident, type HouseholdId, type ResidentId } from "./ids.ts";
import { positionAtStep } from "./life-profile.ts";
import type { ResidentLife } from "./life-types.ts";

function nextOrdinal(foundation: VillageFoundation, household: HouseholdId | null): number | null {
  if (household === null) return null;
  let last = 0;
  for (const person of foundation.identities.residents) {
    if (person.family === household) last = Math.max(last, person.childOrdinal ?? 0);
  }
  return last + 1;
}

interface Enrollment {
  readonly foundation: VillageFoundation;
  readonly record: VillageBirthEvent;
}

function identity(state: VillageBirthState, row: BirthOpportunity): BirthResult<Enrollment> {
  const { foundation } = state;
  const { carrier } = row;
  const household = homeOf(state, carrier);
  const ordinal = nextOrdinal(foundation, household);
  const at = state.life.instant;
  const issue = allocateVillageFact(foundation.identities);
  if (!issue.ok) return err({ code: "FACT_CONFLICT" });
  const fact = issue.value.id;
  const child = registerResident(issue.value.registry, {
    creationEvent: fact,
    bornAt: at,
    family: household,
    childOrdinal: ordinal,
  });
  if (!child.ok || child.value.id !== foundation.identities.nextResident)
    return err({ code: "INVALID_BIRTH" });
  const resident = child.value.id;
  const record: VillageBirthEvent = {
    fact,
    at,
    resident,
    caseId: row.fact,
    carrier,
    household,
    ordinal,
    housing: "NO_HOME",
  };
  const parents = row.parents.map((parent) => ({
    kind: "PARENT" as const,
    parent,
    child: resident,
  }));
  const kinship = [...foundation.kinship, ...parents].sort(compareBonds);
  const extended = { ...foundation, identities: child.value.registry, kinship };
  if (!checkVillageFoundation(extended).ok) return err({ code: "INVALID_BIRTH" });
  return ok({ foundation: extended, record });
}

function cohort(
  state: VillageBirthState,
  foundation: VillageFoundation,
  resident: ResidentId,
): BirthResult<VillageBirthState> {
  const at = state.life.instant;
  const child: ResidentLife = {
    resident,
    birth: { certainty: "EXACT", instant: at },
    position: positionAtStep(0),
    transitions: [],
  };
  const life = { ...state.life, residents: [...state.life.residents, child] };
  const { key, since, events } = state.family;
  const next = createVillageFamily(life, { key, ancestry: foundation.kinship });
  if (!next.ok) return err({ code: "INVALID_FAMILY" });
  const arrivals = [...(state.family.arrivals ?? []), { resident, at }];
  const family = parseVillageFamily({ ...next.value, since, events, arrivals }, life);
  if (!family.ok) return err({ code: "INVALID_FAMILY" });
  return ok({ ...state, life, family: family.value, foundation });
}

/** A duplicate case cannot generate an additional identity, even across a restored cut. */
export function enrollBirth(
  state: VillageBirthState,
  row: BirthOpportunity,
): BirthResult<VillageBirthState> {
  if (state.births.some((birth) => birth.caseId === row.fact))
    return err({ code: "FACT_CONFLICT" });
  const prepared = identity(state, row);
  if (!prepared.ok) return prepared;
  const { record, foundation } = prepared.value;
  const extended = cohort(state, foundation, record.resident);
  if (!extended.ok) return extended;
  const housed = admitChild(extended.value, record);
  if (!housed.ok) return housed;
  return assignCare(housed.value, row, record.resident);
}
