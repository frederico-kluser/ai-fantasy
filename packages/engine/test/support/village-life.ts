/**
 * Synthetic life-course fixtures for the VID-01 tests. Each resident spec
 * creates one identity (TEM-01) and one life seed: an exact birth instant, an
 * explicit birth interval for an approximate founder, or an undated founder
 * with a declared functional position. Every value is synthetic and no clock,
 * randomness, network or model participates.
 */
import type { Result } from "../../src/domain/result.ts";
import type { CalendarSet, Instant } from "../../src/village/calendar.ts";
import type {
  BirthInterval,
  LifeBirthInput,
  LifePosition,
  LifeSeedResident,
  VillageLifeSeed,
  VillageLifeState,
} from "../../src/village/life-types.ts";
import { positionAtStep } from "../../src/village/life-profile.ts";
import { advanceLife, createVillageLifeState } from "../../src/village/life-state.ts";
import {
  allocateVillageFact,
  emptyVillageIdentity,
  registerResident,
  type ResidentId,
  type VillageIdentityRegistry,
} from "../../src/village/ids.ts";
import { referenceCalendar, value } from "./village.ts";

/** One resident to seed; the identity and the life record agree by construction. */
export type LifeResidentSpec =
  | { readonly kind: "EXACT"; readonly instant: Instant }
  | { readonly kind: "APPROXIMATE"; readonly interval: BirthInterval }
  | { readonly kind: "UNKNOWN"; readonly step: number };

/** Calendar, identity registry and life seed of a synthetic campaign. */
export interface LifeCampaignFixture {
  readonly calendar: CalendarSet;
  readonly identities: VillageIdentityRegistry;
  readonly seed: VillageLifeSeed;
}

function birthInput(spec: LifeResidentSpec): LifeBirthInput {
  if (spec.kind === "EXACT") return { certainty: "EXACT", instant: spec.instant };
  if (spec.kind === "APPROXIMATE") return { certainty: "APPROXIMATE", interval: spec.interval };
  return { certainty: "UNKNOWN" };
}

function seedOfResident(spec: LifeResidentSpec, resident: ResidentId): LifeSeedResident {
  const birth = birthInput(spec);
  if (spec.kind !== "UNKNOWN") return { resident, birth };
  return { resident, birth, position: positionAtStep(spec.step) };
}

function addLifeResident(
  identities: VillageIdentityRegistry,
  spec: LifeResidentSpec,
): { readonly identities: VillageIdentityRegistry; readonly seed: LifeSeedResident } {
  const fact = value(allocateVillageFact(identities));
  const bornAt = spec.kind === "EXACT" ? spec.instant : null;
  const registered = value(
    registerResident(fact.registry, {
      creationEvent: fact.id,
      bornAt,
      family: null,
      childOrdinal: null,
    }),
  );
  return {
    identities: registered.registry,
    seed: seedOfResident(spec, registered.id),
  };
}

/** Builds a campaign fixture with identities and seeds in resident-id order. */
export function lifeFixture(
  specs: readonly LifeResidentSpec[],
  calendar: CalendarSet = referenceCalendar(),
): LifeCampaignFixture {
  let identities = emptyVillageIdentity(calendar.epoch);
  const residents: LifeSeedResident[] = [];
  for (const spec of specs) {
    const added = addLifeResident(identities, spec);
    identities = added.identities;
    residents.push(added.seed);
  }
  return { calendar, identities, seed: { residents } };
}

/** Unwraps a result in test support; a failure is a broken fixture. */
export function lifeValue<T, E>(result: Result<T, E>): T {
  return value(result);
}

/** Applies a sequence of closed advances and returns the final state. */
export function advanceMany(state: VillageLifeState, cuts: readonly Instant[]): VillageLifeState {
  return cuts.reduce((current, at) => lifeValue(advanceLife(current, at)), state);
}

/** The functional position of step `step` of the reference profile. */
export function positionOfStep(step: number): LifePosition {
  return positionAtStep(step);
}

/** Creates the life state of a fixture at `at`; a failure is a broken fixture. */
export function createLife(fixture: LifeCampaignFixture, at: Instant): VillageLifeState {
  return lifeValue(createVillageLifeState(fixture.calendar, fixture.identities, fixture.seed, at));
}
