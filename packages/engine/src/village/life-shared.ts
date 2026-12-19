/**
 * Small shared helpers of the village life course (ADR 0044, VID-01): typed
 * failures without repeated fields and the mapping of TEM-01 calendar errors
 * into the life error value.
 */
import type { TimeError } from "./calendar.ts";
import type { ResidentId } from "./ids.ts";
import type { LifeError, LifeErrorCode } from "./life-types.ts";

/** Builds an expected life failure. */
export function lifeFailure(code: LifeErrorCode, details: Omit<LifeError, "code"> = {}): LifeError {
  return { code, ...details };
}

/** Wraps a TEM-01 time failure with the resident it was diagnosed for. */
export function timeFailure(timeError: TimeError, resident?: ResidentId): LifeError {
  return { code: "TIME_ERROR", timeError, ...(resident === undefined ? {} : { resident }) };
}
