/** Care responsibility is a role. Actual attendance remains a VID-03 fact. */
import { err, ok } from "../domain/result.ts";
import type { BirthLoss, BirthOpportunity } from "./birth-schema.ts";
import type { BirthResult, BirthSupport, VillageBirthState } from "./birth-types.ts";
import { familyAt, recordFamilyEvents, type FamilyEvent, type FamilyLink } from "./family.ts";
import { careDemandMinutes } from "./health-care.ts";
import { allocateVillageFact, type ResidentId, type VillageFactId } from "./ids.ts";
import { lifePositionOf } from "./life-state.ts";

/** A death receipt can end care but cannot erase a past family role or an identity. */
export function lost(state: VillageBirthState, resident: ResidentId): boolean {
  return state.losses.some((row) => row.resident === resident);
}

function available(state: VillageBirthState, id: ResidentId): boolean {
  const position = lifePositionOf(state.life, id);
  if (position?.care !== "NONE" || lost(state, id)) return false;
  return position.stage === "ADULT" || position.stage === "ELDER";
}

function supportFor(
  state: VillageBirthState,
  dependent: ResidentId,
  daily: number,
): BirthSupport | null {
  const at = state.life.instant;
  const roles = familyAt(state.family, dependent, at)?.caregivers ?? [];
  const active = state.cases.find((row) => row.carrier === dependent && row.finishedAt === null);
  const added =
    state.plan.opportunities.find((row) => row.fact === active?.caseId)?.caregivers ?? [];
  const support = active === undefined ? "NONE" : active.phase === "EARLY" ? "PARTIAL" : "FULL";
  const required = Math.max(daily, careDemandMinutes(support));
  if (required === 0 || lost(state, dependent)) return null;
  const caregivers = [...new Set([...roles, ...added])]
    .filter((id) => id !== dependent && available(state, id))
    .sort((a, b) => a - b);
  return { dependent, required, caregivers, unassigned: caregivers.length === 0 ? required : 0 };
}

/** Include every living dependent, even when all proposed carers have become unavailable. */
export function currentSupport(state: VillageBirthState): readonly BirthSupport[] {
  const rows: BirthSupport[] = [];
  for (const { resident, position } of state.life.residents) {
    const row = supportFor(state, resident, careDemandMinutes(position.care));
    if (row !== null) rows.push(row);
  }
  return rows;
}

type Change =
  { kind: "CARE"; source: ResidentId; target: ResidentId } | { kind: "END"; link: VillageFactId };

function roles(
  state: VillageBirthState,
  changes: readonly Change[],
): BirthResult<VillageBirthState> {
  if (changes.length === 0) return ok(state);
  const events: FamilyEvent[] = [];
  let identities = state.foundation.identities;
  for (const change of changes) {
    const allocated = allocateVillageFact(identities);
    if (!allocated.ok) return err({ code: "FACT_CONFLICT" });
    identities = allocated.value.registry;
    events.push({ ...change, at: state.life.instant, fact: allocated.value.id });
  }
  const family = recordFamilyEvents(state.life, state.family, events);
  if (!family.ok) return err({ code: "INVALID_FAMILY" });
  return ok({ ...state, family: family.value, foundation: { ...state.foundation, identities } });
}

/** A nomination does not silently turn a lost or dependent person into a caregiver. */
export function assignCare(
  state: VillageBirthState,
  row: BirthOpportunity,
  child: ResidentId,
): BirthResult<VillageBirthState> {
  const carers = row.caregivers.filter((id) => available(state, id));
  return roles(
    state,
    carers.map((source) => ({ kind: "CARE", source, target: child })),
  );
}

function openCare(state: VillageBirthState, id: ResidentId): FamilyLink[] {
  const links = new Map<VillageFactId, FamilyLink>();
  for (const event of state.family.events) {
    if (event.kind === "END") links.delete(event.link);
    else if (event.kind === "CARE" && (event.source === id || event.target === id))
      links.set(event.fact, event);
  }
  return [...links.values()].sort((a, b) => a.fact - b.fact);
}

/** Consume the terminal receipt once. Interrupt an active case only for its carrier. */
export function applyLoss(
  state: VillageBirthState,
  loss: BirthLoss,
): BirthResult<VillageBirthState> {
  const links = openCare(state, loss.resident);
  const cases = state.cases.map((row) =>
    row.carrier === loss.resident && row.finishedAt === null
      ? { ...row, finishedAt: loss.at, phase: "INTERRUPTED" as const }
      : row,
  );
  const next = { ...state, cases, losses: [...state.losses, loss] };
  return roles(
    next,
    links.map(({ fact }) => ({ kind: "END", link: fact })),
  );
}
