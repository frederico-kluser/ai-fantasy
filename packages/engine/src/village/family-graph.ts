/** Ancestry and historical parent roles in the village (VID-04, ADR 0050). */
import { itemAt } from "../domain/lookup.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import { ageInYears } from "./events.ts";
import type { FamilyError } from "./family-types.ts";
import { reachesResident } from "./foundation-check.ts";
import type { KinshipBond } from "./foundation-types.ts";
import type { ResidentId } from "./ids.ts";
import { knownBirthInstant } from "./life-birth.ts";
import { positionAtAge } from "./life-profile.ts";
import type { VillageLifeState } from "./life-types.ts";

/** Local index for one validation. Social parents enter only the cycle check. */
export interface ParentGraph {
  readonly ancestry: Map<ResidentId, ResidentId[]>;
  readonly children: Map<ResidentId, ResidentId[]>;
}

/** The same canonical bond order as the village foundation. */
export function compareBonds(a: KinshipBond, b: KinshipBond): number {
  return a.parent - b.parent || a.child - b.child;
}

/** Verify adulthood at the date of birth or at the start of a social role. */
export function parentAgeFailure(
  life: VillageLifeState,
  resident: ResidentId,
  at: Instant | null,
): "UNVERIFIED_AGE" | "IMPOSSIBLE_AGE" | null {
  const birth = knownBirthInstant(itemAt(life.residents, resident).birth);
  if (at === null || birth === null) return "UNVERIFIED_AGE";
  const age = ageInYears(life.calendar, birth, at);
  if (!age.ok) return "IMPOSSIBLE_AGE";
  const stage = positionAtAge(age.value).stage;
  return stage === "ADULT" || stage === "ELDER" ? null : "IMPOSSIBLE_AGE";
}

/** Add one parent edge unless it would create a cycle, including through a past role. */
export function addParentEdge(graph: ParentGraph, parent: ResidentId, child: ResidentId): boolean {
  const children = graph.children.get(parent) ?? [];
  if (children.includes(child)) return true;
  if (reachesResident(graph.children, child, parent)) return false;
  children.push(child);
  graph.children.set(parent, children);
  return true;
}

function addBond(
  life: VillageLifeState,
  graph: ParentGraph,
  bond: KinshipBond,
): FamilyError | null {
  const { parent, child } = bond;
  if (life.residents[parent] === undefined || life.residents[child] === undefined) {
    return { code: "UNKNOWN_RESIDENT", bond };
  }
  const parents = graph.ancestry.get(child) ?? [];
  if (parents.includes(parent)) return { code: "DUPLICATE_BOND", bond };
  if (parents.length === 2) return { code: "TOO_MANY_PARENTS", bond };
  if (!addParentEdge(graph, parent, child)) return { code: "FAMILY_CYCLE", bond };
  parents.push(parent);
  graph.ancestry.set(child, parents);
  return null;
}

/** Check cycles before ages so the reported cause identifies the closing edge. */
export function parentGraph(
  life: VillageLifeState,
  ancestry: readonly KinshipBond[],
): Result<ParentGraph, FamilyError> {
  const graph: ParentGraph = { ancestry: new Map(), children: new Map() };
  for (const bond of ancestry) {
    const problem = addBond(life, graph, bond);
    if (problem !== null) return err(problem);
  }
  for (const bond of ancestry) {
    const at = knownBirthInstant(itemAt(life.residents, bond.child).birth);
    const code = parentAgeFailure(life, bond.parent, at);
    if (code !== null) return err({ code, bond });
  }
  return ok(graph);
}
