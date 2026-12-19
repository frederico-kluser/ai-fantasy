/**
 * Creation, advance and queries of the village life state (ADR 0044, VID-01).
 * The state stores the value decisions read (stage, care dependency and
 * functional capabilities), the birth record with its uncertainty and the
 * transitions already applied. Advancing is idempotent and applies each step
 * transition once, at the observed birthday under the TEM-01 calendar.
 */
import { err, ok, type Result } from "../domain/result.ts";
import type { CalendarSet, Instant } from "./calendar.ts";
import { checkCalendarSet } from "./calendar-check.ts";
import { ageInYears } from "./events.ts";
import { sameEpoch } from "./foundation-shared.ts";
import {
  checkIdentityRegistry,
  type ResidentId,
  type ResidentIdentity,
  type VillageIdentityRegistry,
} from "./ids.ts";
import { birthDateCertainty, canonicalBirth, knownBirthInstant } from "./life-birth.ts";
import { checkVillageLifeState } from "./life-check.ts";
import { positionAtAge, positionAtStep, stepIndexAtAge, validPosition } from "./life-profile.ts";
import { lifeFailure, timeFailure } from "./life-shared.ts";
import { transitionAtStep } from "./life-timeline.ts";
import {
  LIFE_FORMAT_VERSION,
  LIFE_PROFILE_VERSION,
  type LifeAge,
  type LifeBirth,
  type LifeError,
  type LifeSeedResident,
  type LifeTransition,
  type ResidentLife,
  type VillageLifeSeed,
  type VillageLifeState,
} from "./life-types.ts";

function seedRecords(
  identities: VillageIdentityRegistry,
  seed: VillageLifeSeed,
): Result<ReadonlyMap<number, LifeSeedResident>, LifeError> {
  const records = new Map<number, LifeSeedResident>();
  for (const record of seed.residents) {
    if (!Number.isSafeInteger(record.resident) || record.resident < 0) {
      return err(lifeFailure("UNKNOWN_RESIDENT", { resident: record.resident }));
    }
    if (records.has(record.resident)) {
      return err(
        lifeFailure("INVALID_LIFE_SEED", { resident: record.resident, field: "residents" }),
      );
    }
    if (record.resident >= identities.residents.length) {
      return err(lifeFailure("UNKNOWN_RESIDENT", { resident: record.resident }));
    }
    records.set(record.resident, record);
  }
  for (const identity of identities.residents) {
    if (!records.has(identity.id)) {
      return err(lifeFailure("MISSING_RESIDENT", { resident: identity.id }));
    }
  }
  return ok(records);
}

function initialPosition(
  calendar: CalendarSet,
  record: LifeSeedResident,
  birth: LifeBirth,
  at: Instant,
): Result<ResidentLife["position"], LifeError> {
  if (birth.certainty === "UNKNOWN") {
    if (record.position === undefined) {
      return err(lifeFailure("MISSING_POSITION", { resident: record.resident }));
    }
    return validPosition(record.position)
      ? ok(record.position)
      : err(lifeFailure("INVALID_POSITION", { resident: record.resident }));
  }
  if (record.position !== undefined) {
    return err(lifeFailure("UNEXPECTED_POSITION", { resident: record.resident }));
  }
  const instant = knownBirthInstant(birth);
  if (instant === null) return err(lifeFailure("INVALID_BIRTH", { resident: record.resident }));
  const age = ageInYears(calendar, instant, at);
  return age.ok ? ok(positionAtAge(age.value)) : err(timeFailure(age.error, record.resident));
}

function residentFromSeed(
  calendar: CalendarSet,
  identity: ResidentIdentity,
  record: LifeSeedResident,
  at: Instant,
): Result<ResidentLife, LifeError> {
  const birth = canonicalBirth(identity.id, record.birth, identity.bornAt);
  if (!birth.ok) return birth;
  const position = initialPosition(calendar, record, birth.value, at);
  if (!position.ok) return position;
  return ok({
    resident: identity.id,
    birth: birth.value,
    position: position.value,
    transitions: [],
  });
}

/**
 * Creates the canonical life state of a campaign at `at`. Every identity of
 * the TEM-01 registry needs one seed; an exact seed must match the identity's
 * `bornAt` and a founder without one accepts an explicit interval or remains
 * unknown. An unknown founder needs an explicit position, since no date or
 * legacy band may supply one.
 */
export function createVillageLifeState(
  calendar: CalendarSet,
  identities: VillageIdentityRegistry,
  seed: VillageLifeSeed,
  at: Instant,
): Result<VillageLifeState, LifeError> {
  if (!Number.isSafeInteger(at)) {
    return err(lifeFailure("INVALID_INSTANT", { target: at }));
  }
  if (!checkCalendarSet(calendar).ok) {
    return err(lifeFailure("INVALID_CALENDAR", { field: "calendar" }));
  }
  if (!checkIdentityRegistry(identities).ok) {
    return err(lifeFailure("INVALID_LIFE_SEED", { field: "identities" }));
  }
  if (!sameEpoch(calendar.epoch, identities.epoch)) {
    return err(lifeFailure("INVALID_LIFE_SEED", { field: "epoch" }));
  }
  const records = seedRecords(identities, seed);
  if (!records.ok) return records;
  const residents: ResidentLife[] = [];
  for (const identity of identities.residents) {
    const record = records.value.get(identity.id);
    if (record === undefined) {
      return err(lifeFailure("MISSING_RESIDENT", { resident: identity.id }));
    }
    const resident = residentFromSeed(calendar, identity, record, at);
    if (!resident.ok) return resident;
    residents.push(resident.value);
  }
  return checkVillageLifeState({
    formatVersion: LIFE_FORMAT_VERSION,
    profile: LIFE_PROFILE_VERSION,
    calendar,
    since: at,
    instant: at,
    residents,
  });
}

function advanceResident(
  calendar: CalendarSet,
  resident: ResidentLife,
  to: Instant,
): Result<ResidentLife, LifeError> {
  const birthInstant = knownBirthInstant(resident.birth);
  if (birthInstant === null) return ok(resident);
  const age = ageInYears(calendar, birthInstant, to);
  if (!age.ok) return err(timeFailure(age.error, resident.resident));
  const endStep = stepIndexAtAge(age.value);
  if (endStep <= resident.position.step) return ok(resident);
  const added: LifeTransition[] = [];
  for (let step = resident.position.step + 1; step <= endStep; step += 1) {
    const transition = transitionAtStep(calendar, resident.resident, resident.birth, step);
    if (!transition.ok) return transition;
    added.push(transition.value);
  }
  return ok({
    ...resident,
    position: positionAtStep(endStep),
    transitions: [...resident.transitions, ...added],
  });
}

/**
 * Advances the life state to the closed instant `to` (never backwards). Each
 * step transition between the stored position and the age at `to` is appended
 * once at its observed birthday; repeating the call or reopening the state
 * returns the same record.
 */
export function advanceLife(
  state: VillageLifeState,
  to: Instant,
): Result<VillageLifeState, LifeError> {
  if (!Number.isSafeInteger(to)) {
    return err(lifeFailure("INVALID_INSTANT", { target: to }));
  }
  const checked = checkVillageLifeState(state);
  if (!checked.ok) return checked;
  if (to < state.instant) {
    return err(lifeFailure("PAST_INSTANT", { instant: state.instant, target: to }));
  }
  if (to === state.instant) return ok(state);
  const residents: ResidentLife[] = [];
  for (const resident of state.residents) {
    const advanced = advanceResident(state.calendar, resident, to);
    if (!advanced.ok) return advanced;
    residents.push(advanced.value);
  }
  return ok({ ...state, instant: to, residents });
}

function residentRecord(state: VillageLifeState, resident: ResidentId): ResidentLife | null {
  if (!Number.isSafeInteger(resident) || resident < 0) return null;
  const record = state.residents[resident];
  return record !== undefined && record.resident === resident ? record : null;
}

/** The stored position used in decisions, or null for an unknown resident id. */
export function lifePositionOf(
  state: VillageLifeState,
  resident: ResidentId,
): ResidentLife["position"] | null {
  return residentRecord(state, resident)?.position ?? null;
}

/**
 * Chronological age read from the birth record and the state calendar, with
 * its certainty. An undated founder returns `null`; a date before the birth or
 * an unknown resident is a typed failure.
 */
export function lifeAgeAt(
  state: VillageLifeState,
  resident: ResidentId,
  at: Instant,
): Result<LifeAge | null, LifeError> {
  const checked = checkVillageLifeState(state);
  if (!checked.ok) return checked;
  const record = residentRecord(state, resident);
  if (record === null) return err(lifeFailure("UNKNOWN_RESIDENT", { resident }));
  if (!Number.isSafeInteger(at)) return err(lifeFailure("INVALID_INSTANT", { target: at }));
  const instant = knownBirthInstant(record.birth);
  const certainty = birthDateCertainty(record.birth);
  if (instant === null || certainty === null) return ok(null);
  const age = ageInYears(state.calendar, instant, at);
  if (!age.ok) return err(timeFailure(age.error, resident));
  return ok({ years: age.value, certainty });
}
