/**
 * Shared validation, comparison and error helpers of the village checkpoint
 * codec (ARQ-02). Version support is an exact policy: the engine rules and
 * every format version must match the running engine, so a reader never gives
 * an unknown version a permissive reading. Values are compared by canonical
 * text, which ignores object key order but keeps arrays in their declared
 * order.
 */
import { ENGINE_VERSION } from "../meta.ts";
import { canonicalize } from "../session/canonical.ts";
import { ARCHIVE_FORMAT_VERSION } from "./archive-types.ts";
import { DRAW_ADDRESS_VERSION } from "./draws.ts";
import {
  VILLAGE_LOG_FORMAT_VERSION,
  type VillageCheckpointError,
  type VillageCheckpointErrorCode,
  type VillageFormatVersions,
} from "./checkpoint-types.ts";

const DIGEST_PATTERN = /^[0-9a-f]{16}$/;
const TRANSACTION_INT_MAX = 4_294_967_295;

export function isDigest(value: unknown): value is string {
  return typeof value === "string" && DIGEST_PATTERN.test(value);
}

export function isSafeNonNegative(value: unknown): value is number {
  return Number.isSafeInteger(value) && (value as number) >= 0;
}

export function isSafePositive(value: unknown): value is number {
  return Number.isSafeInteger(value) && (value as number) >= 1;
}

export function isUint32(value: unknown): value is number {
  return isSafeNonNegative(value) && value <= TRANSACTION_INT_MAX;
}

export function isRecord(value: unknown): value is Readonly<Record<string, unknown>> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** Compares two engine values by their canonical text. */
export function sameVillageValue(first: unknown, second: unknown): boolean {
  return canonicalize(first) === canonicalize(second);
}

/** Readable expected/actual value for a diagnostic; strings stay bare. */
export function describeVillageValue(value: unknown): string {
  if (value === undefined) return "undefined";
  return typeof value === "string" ? value : canonicalize(value);
}

export function checkpointFailure(
  code: VillageCheckpointErrorCode,
  extra: Omit<VillageCheckpointError, "code"> = {},
): VillageCheckpointError {
  return { code, ...extra };
}

/** Versions written by the running engine and accepted by this reader. */
export function currentVillageFormatVersions(): VillageFormatVersions {
  return {
    engine: ENGINE_VERSION,
    archive: ARCHIVE_FORMAT_VERSION,
    draws: DRAW_ADDRESS_VERSION,
    log: VILLAGE_LOG_FORMAT_VERSION,
  };
}

function versionFailure(field: string, actual: unknown, expected: unknown): VillageCheckpointError {
  return checkpointFailure("VERSION_MISMATCH", {
    field,
    expected: describeVillageValue(expected),
    actual: describeVillageValue(actual),
  });
}

/**
 * Exact compatibility policy: engine rules and every format version must be
 * the ones supported by this reader. There is no permissive reading.
 */
export function checkVillageFormatVersions(
  versions: VillageFormatVersions,
): VillageCheckpointError | null {
  const current = currentVillageFormatVersions();
  if (versions.engine !== current.engine)
    return versionFailure("engine", versions.engine, current.engine);
  if (versions.archive !== current.archive) {
    return versionFailure("archive", versions.archive, current.archive);
  }
  if (versions.draws !== current.draws)
    return versionFailure("draws", versions.draws, current.draws);
  if (versions.log !== current.log) return versionFailure("log", versions.log, current.log);
  return null;
}
