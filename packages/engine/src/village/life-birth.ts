/**
 * Birth records of the village life course (ADR 0044, VID-01). An exact birth
 * instant matches the TEM-01 identity; a founder without a detailed date keeps
 * an explicit interval and one deterministic midpoint imputation, recorded at
 * creation. A presentation band never becomes a date: it is not an input here.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { floorDiv, type Instant } from "./calendar.ts";
import type { ResidentId } from "./ids.ts";
import type {
  BirthImputation,
  BirthInterval,
  LifeBirth,
  LifeBirthInput,
  LifeDateCertainty,
  LifeError,
} from "./life-types.ts";

/** The recorded midpoint of a birth interval, or null when the interval is invalid. */
export function birthMidpoint(interval: BirthInterval): Instant | null {
  if (
    !Number.isSafeInteger(interval.earliest) ||
    !Number.isSafeInteger(interval.latest) ||
    interval.earliest > interval.latest
  ) {
    return null;
  }
  const span = interval.latest - interval.earliest;
  if (!Number.isSafeInteger(span)) return null;
  const at = interval.earliest + floorDiv(span, 2);
  return Number.isSafeInteger(at) ? ((at + 0) as Instant) : null;
}

function approximateBirth(interval: BirthInterval): BirthImputation | null {
  const at = birthMidpoint(interval);
  return at === null ? null : { method: "MIDPOINT", at };
}

/**
 * Canonical birth record of one identity. An exact instant must equal the
 * identity's TEM-01 birth instant; an identity without one accepts only an
 * explicit interval or an unknown record. Approximate records receive one
 * midpoint imputation, which the state keeps and never recomputes later.
 */
export function canonicalBirth(
  resident: ResidentId,
  input: LifeBirthInput,
  identityBornAt: Instant | null,
): Result<LifeBirth, LifeError> {
  if (identityBornAt !== null) {
    const same = input.certainty === "EXACT" && input.instant === identityBornAt;
    return same
      ? ok({ certainty: "EXACT", instant: identityBornAt })
      : err({ code: "INVALID_BIRTH", resident, field: "birth" });
  }
  if (input.certainty === "EXACT") {
    return err({ code: "INVALID_BIRTH", resident, field: "birth" });
  }
  if (input.certainty === "UNKNOWN") return ok({ certainty: "UNKNOWN" });
  const imputation = approximateBirth(input.interval);
  if (imputation === null) return err({ code: "INVALID_BIRTH", resident, field: "interval" });
  return ok({
    certainty: "APPROXIMATE",
    interval: { earliest: input.interval.earliest, latest: input.interval.latest },
    imputation,
  });
}

/** The birth instant used for age and calendar events; null for an undated founder. */
export function knownBirthInstant(birth: LifeBirth): Instant | null {
  if (birth.certainty === "EXACT") return birth.instant;
  if (birth.certainty === "APPROXIMATE") return birth.imputation.at;
  return null;
}

/** Certainty of the dated birth used in transitions and events; null when undated. */
export function birthDateCertainty(birth: LifeBirth): LifeDateCertainty | null {
  if (birth.certainty === "EXACT") return "EXACT";
  if (birth.certainty === "APPROXIMATE") return "APPROXIMATE";
  return null;
}

/** Whether a stored birth record is internally consistent and fully identified. */
export function validStoredBirth(birth: LifeBirth): boolean {
  if (birth.certainty === "EXACT") return Number.isSafeInteger(birth.instant);
  if (birth.certainty === "UNKNOWN") return true;
  const interval = birth.interval;
  if (
    !Number.isSafeInteger(interval.earliest) ||
    !Number.isSafeInteger(interval.latest) ||
    !Number.isSafeInteger(birth.imputation.at)
  ) {
    return false;
  }
  return birthMidpoint(interval) === birth.imputation.at;
}
