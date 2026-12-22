/** Validate the same opening revision of the four books before admitting a plan. */
import { err, ok } from "../domain/result.ts";
import { canonicalize } from "../session/canonical.ts";
import {
  birthLossesSchema,
  birthPlanSchema,
  type BirthLoss,
  type VillageBirthPlan,
} from "./birth-schema.ts";
import type { BirthResult, VillageBirthContext, VillageBirthState } from "./birth-types.ts";
import { familyAt, parseVillageFamily } from "./family.ts";
import { parseVillageFoundation } from "./foundation-schema.ts";
import { parseVillageHousing } from "./housing-schema.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";
import { knownBirthInstant } from "./life-birth.ts";
import { parseVillageLifeState } from "./life-schema.ts";

function sameCohort({ foundation, life, family }: VillageBirthContext): boolean {
  if (canonicalize(foundation.calendar) !== canonicalize(life.calendar)) return false;
  if (canonicalize(foundation.kinship) !== canonicalize(family.ancestry)) return false;
  if (foundation.identities.nextResident !== life.residents.length) return false;
  return life.residents.every(({ resident, birth }) => {
    const at = birth.certainty === "EXACT" ? birth.instant : null;
    return foundation.identities.residents[resident]?.bornAt === at;
  });
}

function reconciled(books: VillageBirthContext, loss: BirthLoss): boolean {
  const { at, resident } = loss;
  const row = books.life.residents[resident];
  if (row === undefined || at > books.life.instant) return false;
  const born = knownBirthInstant(row.birth);
  if (born !== null && at < born) return false;
  const roles = familyAt(books.family, resident, books.family.instant);
  if (roles === null || roles.caregivers.length > 0 || roles.dependents.length > 0) return false;
  return !books.housing.transitions.some(
    (change) => change.actor === resident && change.effectiveAt >= at,
  );
}

function priorBooks(books: VillageBirthContext, raw: unknown): VillageBirthContext | null {
  const losses = birthLossesSchema.safeParse(raw === undefined ? [] : raw);
  if (!losses.success) return null;
  const facts = usedFacts(books);
  for (const loss of losses.data) {
    if (facts.has(loss.fact) || !reconciled(books, loss)) return null;
    facts.add(loss.fact);
  }
  return { ...books, losses: losses.data };
}

function opening(context: VillageBirthContext): VillageBirthContext | null {
  const foundation = parseVillageFoundation(context.foundation);
  const life = parseVillageLifeState(context.life);
  if (!foundation.ok || !life.ok) return null;
  const family = parseVillageFamily(context.family, life.value);
  const housing = parseVillageHousing(context.housing, foundation.value);
  if (!family.ok || !housing.ok) return null;
  const books = {
    foundation: foundation.value,
    life: life.value,
    family: family.value,
    housing: housing.value,
  };
  if (books.housing.transitions.some((row) => row.effectiveAt > books.life.instant)) return null;
  return sameCohort(books) ? priorBooks(books, context.losses) : null;
}

function usedFacts(context: VillageBirthContext): Set<VillageFactId> {
  const { residents, households, places } = context.foundation.identities;
  return new Set([
    ...[...residents, ...households, ...places].map((row) => row.createdBy),
    ...context.family.events.map((row) => row.fact),
    ...context.housing.transitions.map((row) => row.fact),
    ...(context.losses ?? []).map((row) => row.fact),
    ...context.housing.notices.map((row) => row.fact),
  ]);
}

function references(context: VillageBirthContext, plan: VillageBirthPlan): boolean {
  const living = (id: ResidentId) => context.life.residents[id] !== undefined;
  for (const row of plan.opportunities) {
    if (![row.carrier, ...row.parents, ...row.caregivers].every(living)) return false;
  }
  for (const move of plan.moves) {
    if (![move.resident, ...move.dependents].every(living)) return false;
    if (context.foundation.places[move.to] === undefined) return false;
  }
  const lost = [...(context.losses ?? []), ...plan.losses].map((row) => row.resident);
  return lost.every(living) && new Set(lost).size === lost.length;
}

function nextFact(context: VillageBirthContext, plan: VillageBirthPlan): number | null {
  const floor = context.foundation.identities.nextFact;
  if (plan.opportunities.some((row) => row.fact < floor)) return null;
  const used = usedFacts(context);
  for (const row of [...plan.opportunities, ...plan.moves, ...plan.losses]) {
    if (row.at < context.life.instant || used.has(row.fact)) return null;
    used.add(row.fact);
  }
  let next = context.foundation.identities.nextFact;
  for (const id of used) next = Math.max(next, id + 1);
  return Number.isSafeInteger(next) ? next : null;
}

/** Reserve stable external fact ids once before allocating birth and role facts. */
export function openBirthPlan(
  context: VillageBirthContext,
  raw: unknown,
): BirthResult<VillageBirthState> {
  const books = opening(context);
  if (books === null) return err({ code: "INVALID_BIRTH_CONTEXT" });
  const parsed = birthPlanSchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_BIRTH_PLAN" });
  const plan = parsed.data;
  if (!references(books, plan)) return err({ code: "INVALID_BIRTH_PLAN" });
  const next = nextFact(books, plan);
  if (next === null) return err({ code: "FACT_CONFLICT" });
  const identities = { ...books.foundation.identities, nextFact: next };
  const foundation = { ...books.foundation, identities };
  return ok({
    ...books,
    foundation,
    formatVersion: 1,
    profile: 1,
    plan,
    cases: [],
    births: [],
    losses: books.losses ?? [],
    support: [],
  });
}
