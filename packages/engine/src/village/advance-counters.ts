/**
 * Passive counters of the village advance (village.md §3.4 and §8, ADR 0038,
 * TEM-05). A counter holds a level and the remainder of the division by its
 * time unit, so a constant rate accumulates exactly: z = scale × level +
 * remainder, z advances by rate × seconds before dividing again. Threshold
 * crossings are detected from the side of z before and after the step; a
 * crossing is consumed once and is re-armed when the level returns to the
 * other side. Every operation is integer arithmetic checked against the safe
 * integer range.
 */
import { compareIds } from "../domain/ids.ts";
import { div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import type {
  PassiveCounter,
  PassiveCounterId,
  PassiveThreshold,
  ThresholdCrossing,
  VillageAdvanceError,
} from "./advance-types.ts";
import { TRANSACTION_INT_MAX } from "./transaction-types.ts";

/** Earliest threshold wake of a set of counters. */
export interface ThresholdWake {
  readonly instant: Instant;
  readonly counterIds: readonly PassiveCounterId[];
}

function shapeProblem(counter: PassiveCounter): string | null {
  if (!Number.isSafeInteger(counter.id) || counter.id < 0) return "id";
  if (!Number.isSafeInteger(counter.scale) || counter.scale < 1) return "scale";
  if (!Number.isSafeInteger(counter.rate)) return "rate";
  return null;
}

function rangeProblem(counter: PassiveCounter): string | null {
  if (!Number.isSafeInteger(counter.min) || !Number.isSafeInteger(counter.max)) return "bounds";
  if (counter.min > counter.max) return "bounds";
  if (!Number.isSafeInteger(counter.level)) return "level";
  if (counter.level < counter.min || counter.level > counter.max) return "level";
  if (!Number.isSafeInteger(counter.remainder)) return "remainder";
  if (counter.remainder < 0 || counter.remainder >= counter.scale) return "remainder";
  return null;
}

function zoneProblem(counter: PassiveCounter): string | null {
  const minZ = counter.scale * counter.min;
  const maxZ = counter.scale * counter.max;
  const levelZ = counter.scale * counter.level + counter.remainder;
  if (!Number.isSafeInteger(minZ) || !Number.isSafeInteger(maxZ)) return "bounds";
  if (!Number.isSafeInteger(levelZ)) return "level";
  return null;
}

function thresholdProblem(counter: PassiveCounter, threshold: PassiveThreshold): string | null {
  if (!Number.isSafeInteger(threshold.level)) return "thresholds";
  if (threshold.level < counter.min || threshold.level > counter.max) return "thresholds";
  return null;
}

function counterProblem(counter: PassiveCounter): string | null {
  const width = shapeProblem(counter) ?? rangeProblem(counter) ?? zoneProblem(counter);
  if (width !== null) return width;
  const seen = new Set<string>();
  for (const threshold of counter.thresholds) {
    const problem = thresholdProblem(counter, threshold);
    if (problem !== null) return problem;
    const key = `${threshold.level}:${threshold.direction}`;
    if (seen.has(key)) return "thresholds";
    seen.add(key);
  }
  return null;
}

function directionOrder(direction: PassiveThreshold["direction"]): number {
  return direction === "RISE" ? 0 : 1;
}

function compareThresholds(first: PassiveThreshold, second: PassiveThreshold): number {
  if (first.level !== second.level) return first.level < second.level ? -1 : 1;
  return directionOrder(first.direction) - directionOrder(second.direction);
}

/** Validates and canonicalizes one passive counter (thresholds sorted, no duplicates). */
export function normalizeCounter(
  counter: PassiveCounter,
): Result<PassiveCounter, VillageAdvanceError> {
  const problem = counterProblem(counter);
  if (problem !== null) {
    return err({ code: "INVALID_COUNTER", counterId: counter.id, field: problem });
  }
  const thresholds = [...counter.thresholds].sort(compareThresholds);
  return ok({
    id: counter.id,
    level: counter.level,
    remainder: counter.remainder,
    rate: counter.rate,
    scale: counter.scale,
    min: counter.min,
    max: counter.max,
    thresholds,
  });
}

/** Validates and canonicalizes a passive counter; the same check state creation uses. */
export function createPassiveCounter(
  counter: PassiveCounter,
): Result<PassiveCounter, VillageAdvanceError> {
  return normalizeCounter(counter);
}

/** Validates, sorts and deduplicates a counter list by id. */
export function normalizeCounters(
  counters: readonly PassiveCounter[],
): Result<readonly PassiveCounter[], VillageAdvanceError> {
  const normalized: PassiveCounter[] = [];
  const seen = new Set<number>();
  for (const counter of counters) {
    const checked = normalizeCounter(counter);
    if (!checked.ok) return checked;
    if (seen.has(checked.value.id)) {
      return err({
        code: "INVALID_COUNTER",
        counterId: checked.value.id,
        field: "id",
      });
    }
    seen.add(checked.value.id);
    normalized.push(checked.value);
  }
  return ok(normalized.sort((first, second) => compareIds(first.id, second.id)));
}

function splitZ(z: number, scale: number): { readonly level: number; readonly remainder: number } {
  const quotient = div(z, scale);
  const remainder = z - quotient * scale;
  if (remainder < 0) return { level: quotient - 1, remainder: remainder + scale };
  return { level: quotient, remainder };
}

function thresholdBoundary(threshold: PassiveThreshold, scale: number): number | null {
  if (threshold.direction === "RISE") return scale * threshold.level;
  const boundary = scale * threshold.level + (scale - 1);
  return Number.isSafeInteger(boundary) ? boundary : null;
}

function crossedThreshold(
  threshold: PassiveThreshold,
  startZ: number,
  endZ: number,
  scale: number,
): boolean {
  const boundary = thresholdBoundary(threshold, scale);
  if (boundary === null) return false;
  if (threshold.direction === "RISE") return startZ < boundary && endZ >= boundary;
  return startZ > boundary && endZ <= boundary;
}

interface IntegrationStep {
  readonly counter: PassiveCounter;
  readonly crossings: readonly ThresholdCrossing[];
}

function integrateCounter(
  counter: PassiveCounter,
  delta: number,
  instant: Instant,
): Result<IntegrationStep, VillageAdvanceError> {
  const startZ = counter.scale * counter.level + counter.remainder;
  const change = counter.rate * delta;
  if (!Number.isSafeInteger(change)) {
    return err(overflowError(counter, instant, "rate"));
  }
  const moved = startZ + change;
  if (!Number.isSafeInteger(moved)) {
    return err(overflowError(counter, instant, "level"));
  }
  const endZ = clampedZ(counter, moved);
  const split = splitZ(endZ, counter.scale);
  return ok({
    counter: {
      id: counter.id,
      level: split.level,
      remainder: split.remainder,
      rate: counter.rate,
      scale: counter.scale,
      min: counter.min,
      max: counter.max,
      thresholds: counter.thresholds,
    },
    crossings: crossingsOfCounter(counter, startZ, endZ),
  });
}

function overflowError(
  counter: PassiveCounter,
  instant: Instant,
  field: string,
): VillageAdvanceError {
  return { code: "COUNTER_OVERFLOW", instant, counterId: counter.id, field };
}

function clampedZ(counter: PassiveCounter, moved: number): number {
  const minZ = counter.scale * counter.min;
  const maxZ = counter.scale * counter.max;
  return Math.min(maxZ, Math.max(minZ, moved));
}

function crossingsOfCounter(
  counter: PassiveCounter,
  startZ: number,
  endZ: number,
): readonly ThresholdCrossing[] {
  return counter.thresholds
    .filter((threshold) => crossedThreshold(threshold, startZ, endZ, counter.scale))
    .map((threshold) => ({
      counterId: counter.id,
      level: threshold.level,
      direction: threshold.direction,
    }));
}

export interface CounterIntegration {
  readonly counters: readonly PassiveCounter[];
  readonly crossings: readonly ThresholdCrossing[];
}

/** Advances every counter by `delta` seconds and reports the crossings at the end. */
export function integrateCounters(
  counters: readonly PassiveCounter[],
  delta: number,
  instant: Instant,
): Result<CounterIntegration, VillageAdvanceError> {
  const nextCounters: PassiveCounter[] = [];
  const crossings: ThresholdCrossing[] = [];
  for (const counter of counters) {
    const stepped = integrateCounter(counter, delta, instant);
    if (!stepped.ok) return stepped;
    nextCounters.push(stepped.value.counter);
    crossings.push(...stepped.value.crossings);
  }
  return ok({ counters: nextCounters, crossings });
}

function ceilDiv(numerator: number, denominator: number): number {
  const quotient = div(numerator, denominator);
  return numerator % denominator === 0 ? quotient : quotient + 1;
}

function thresholdOffset(counter: PassiveCounter, threshold: PassiveThreshold): number | null {
  const z = counter.scale * counter.level + counter.remainder;
  if (threshold.direction === "RISE") {
    if (counter.rate <= 0) return null;
    const limit = counter.scale * threshold.level;
    if (z >= limit) return null;
    return ceilDiv(limit - z, counter.rate);
  }
  if (counter.rate >= 0) return null;
  const boundary = thresholdBoundary(threshold, counter.scale);
  if (boundary === null || z <= boundary) return null;
  return ceilDiv(z - boundary, -counter.rate);
}

function counterNextInstant(counter: PassiveCounter, instant: Instant): number | null {
  let earliest: number | null = null;
  for (const threshold of counter.thresholds) {
    const offset = thresholdOffset(counter, threshold);
    if (offset === null) continue;
    if (earliest === null || offset < earliest) earliest = offset;
  }
  if (earliest === null) return null;
  const at = instant + earliest;
  if (!Number.isSafeInteger(at) || at > TRANSACTION_INT_MAX) return null;
  return at;
}

/** Earliest threshold crossing of any counter after its closed instant. */
export function nextThresholdWake(
  counters: readonly PassiveCounter[],
  instant: Instant,
): ThresholdWake | null {
  let earliest: number | null = null;
  let ids: PassiveCounterId[] = [];
  for (const counter of counters) {
    const at = counterNextInstant(counter, instant);
    if (at === null) continue;
    if (earliest === null || at < earliest) {
      earliest = at;
      ids = [counter.id];
    } else if (at === earliest) {
      ids.push(counter.id);
    }
  }
  if (earliest === null) return null;
  return { instant: earliest as Instant, counterIds: ids };
}

/** Applies rule-provided counter replacements and keeps the list ordered by id. */
export function mergeCounterUpdates(
  counters: readonly PassiveCounter[],
  updates: readonly PassiveCounter[],
  instant: Instant,
): Result<readonly PassiveCounter[], VillageAdvanceError> {
  let merged: PassiveCounter[] = [...counters];
  for (const update of updates) {
    const checked = normalizeCounter(update);
    if (!checked.ok) return err({ ...checked.error, instant });
    const replacement = checked.value;
    const known = merged.some((counter) => counter.id === replacement.id);
    merged = known
      ? merged.map((counter) => (counter.id === replacement.id ? replacement : counter))
      : [...merged, replacement];
  }
  return ok(merged.sort((first, second) => compareIds(first.id, second.id)));
}
