/**
 * Public entry to the village family graph and its addressed initial
 * sensitivities (VID-04, ADR 0050). No role implies another or rewrites
 * the declared ancestry. A failed batch never changes the last valid state.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { canonicalize } from "../session/canonical.ts";
import { hashState } from "../session/hash.ts";
import { compareEvents, replayRoles, type RoleHistory } from "./family-events.ts";
import { compareBonds, parentGraph } from "./family-graph.ts";
import {
  familyEventsSchema,
  familySeedSchema,
  familyVersionProbe,
  villageFamilySchema,
} from "./family-schema.ts";
import {
  FAMILY_FORMAT_VERSION,
  FAMILY_PROFILE_VERSION,
  type FamilyError,
  type FamilyEvent,
  type FamilySeed,
  type VillageFamily,
} from "./family-types.ts";
import { familyVariation } from "./family-variation.ts";
import { knownBirthInstant } from "./life-birth.ts";
import { parseVillageLifeState } from "./life-schema.ts";
import type { VillageLifeState } from "./life-types.ts";

export * from "./family-types.ts";
export { villageFamilySchema } from "./family-schema.ts";
export { familyAt } from "./family-events.ts";

interface CheckedFamily {
  readonly family: VillageFamily;
  readonly history: RoleHistory;
}

function cohortHash(life: VillageLifeState): string {
  const births = life.residents.map(({ resident, birth }) => ({ resident, birth }));
  return hashState({ calendar: life.calendar, births });
}

/** Build the opening graph at the current life instant, before any role facts. */
export function createVillageFamily(
  life: VillageLifeState,
  seed: FamilySeed,
): Result<VillageFamily, FamilyError> {
  if (!parseVillageLifeState(life).ok) return err({ code: "INVALID_LIFE" });
  const parsed = familySeedSchema.safeParse(seed);
  if (!parsed.success) return err({ code: "INVALID_FAMILY" });
  const { ancestry, key } = parsed.data;
  const graph = parentGraph(life, ancestry.sort(compareBonds));
  if (!graph.ok) return graph;
  const variation = familyVariation(key, life.residents, graph.value);
  if (!variation.ok) return variation;
  return ok({
    formatVersion: FAMILY_FORMAT_VERSION,
    profile: FAMILY_PROFILE_VERSION,
    cohort: cohortHash(life),
    since: life.instant,
    instant: life.instant,
    key,
    ancestry,
    variation: variation.value,
    events: [],
  });
}

function readDocument(raw: unknown): Result<VillageFamily, FamilyError> {
  const version = familyVersionProbe.safeParse(raw);
  if (
    version.success &&
    (version.data.formatVersion !== FAMILY_FORMAT_VERSION ||
      version.data.profile !== FAMILY_PROFILE_VERSION)
  )
    return err({ code: "UNSUPPORTED_FAMILY_VERSION" });
  const parsed = villageFamilySchema.safeParse(raw);
  return parsed.success ? ok(parsed.data) : err({ code: "INVALID_FAMILY" });
}

function joinedAfterOpening(life: VillageLifeState, since: VillageFamily["since"]) {
  return life.residents.flatMap(({ resident, birth }) => {
    const at = knownBirthInstant(birth);
    return at !== null && at > since ? [{ resident, at }] : [];
  });
}

function documentFailure(life: VillageLifeState, family: VillageFamily): FamilyError | null {
  if (!parseVillageLifeState(life).ok) return { code: "INVALID_LIFE" };
  if (cohortHash(life) !== family.cohort) return { code: "COHORT_MISMATCH" };
  if (family.since < life.since || family.instant < family.since || family.instant > life.instant) {
    return { code: "INVALID_FAMILY" };
  }
  const expected = joinedAfterOpening(life, family.since);
  if (canonicalize(expected) !== canonicalize(family.arrivals ?? []))
    return { code: "COHORT_MISMATCH" };
  const ordered = [...family.ancestry].sort(compareBonds);
  if (ordered.some((bond, index) => bond !== family.ancestry[index])) {
    return { code: "INVALID_FAMILY" };
  }
  return null;
}

function checkFamily(raw: unknown, life: VillageLifeState): Result<CheckedFamily, FamilyError> {
  const parsed = readDocument(raw);
  if (!parsed.ok) return parsed;
  const family = parsed.value;
  const problem = documentFailure(life, family);
  if (problem !== null) return err(problem);
  const graph = parentGraph(life, family.ancestry);
  if (!graph.ok) return graph;
  const variation = familyVariation(family.key, life.residents, graph.value);
  if (!variation.ok) return variation;
  if (canonicalize(variation.value) !== canonicalize(family.variation)) {
    return err({ code: "VARIATION_MISMATCH" });
  }
  const history: RoleHistory = {
    graph: graph.value,
    active: new Map(),
    roles: new Set(),
    seen: new Set(),
  };
  const failure = replayRoles(life, history, family.events, family.since, family.instant);
  return failure === null ? ok({ family, history }) : err(failure);
}

/** Validate the serialized document and replay its graph, every draw and every role. */
export function parseVillageFamily(
  raw: unknown,
  life: VillageLifeState,
): Result<VillageFamily, FamilyError> {
  const checked = checkFamily(raw, life);
  return checked.ok ? ok(checked.value.family) : checked;
}

/**
 * Append a batch in canonical order and close the history at the life instant.
 * The caller allocates the stable fact ids. Retroactive changes are refused.
 */
export function recordFamilyEvents(
  life: VillageLifeState,
  previous: VillageFamily,
  events: readonly FamilyEvent[],
): Result<VillageFamily, FamilyError> {
  const checked = checkFamily(previous, life);
  if (!checked.ok) return checked;
  const { family, history } = checked.value;
  const batch = familyEventsSchema.safeParse(events);
  if (!batch.success) return err({ code: "INVALID_FAMILY" });
  const added = batch.data.sort(compareEvents);
  const failure = replayRoles(life, history, added, family.instant, life.instant);
  if (failure !== null) return err(failure);
  return ok({ ...family, instant: life.instant, events: [...family.events, ...added] });
}
