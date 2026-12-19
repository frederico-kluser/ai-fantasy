/**
 * Page verification of a confirmed village log (ARQ-02). Each page must match
 * its manifest header, record count, version and canonical digest. Inspection
 * walks the manifest in order and stops at the first invalid page, keeping the
 * last intact prefix root readable; pages outside the confirmed manifest are
 * ignored.
 */
import type {
  VillageCheckpointError,
  VillageIntactPrefix,
  VillageLogInspection,
  VillageLogSegment,
  VillageManifest,
  VillageManifestSegment,
} from "./checkpoint-types.ts";
import { VILLAGE_LOG_FORMAT_VERSION, VILLAGE_LOG_ORIGIN } from "./checkpoint-types.ts";
import { checkpointFailure } from "./checkpoint-shared.ts";
import { checkVillageLogSegment, checkVillageManifest } from "./checkpoint-segment.ts";

const ORIGIN_INTACT: VillageIntactPrefix = {
  segments: 0,
  records: 0,
  root: VILLAGE_LOG_ORIGIN,
};

function segmentVersionFailure(
  segment: VillageLogSegment,
  ref: VillageManifestSegment,
): VillageCheckpointError | null {
  if (segment.formatVersion === VILLAGE_LOG_FORMAT_VERSION) return null;
  return checkpointFailure("UNSUPPORTED_LOG_VERSION", {
    field: "formatVersion",
    segment: ref.sequence,
    version: segment.formatVersion,
  });
}

function segmentCountFailure(
  segment: VillageLogSegment,
  ref: VillageManifestSegment,
): VillageCheckpointError | null {
  const sameHeader =
    segment.sequence === ref.sequence &&
    segment.first === ref.first &&
    segment.last === ref.last &&
    segment.previous === ref.previous;
  if (!sameHeader) {
    return checkpointFailure("SEGMENT_MISMATCH", {
      field: "header",
      segment: ref.sequence,
      position: ref.first,
    });
  }
  const expected = ref.last - ref.first + 1;
  if (segment.records.length === expected) return null;
  const code = segment.records.length < expected ? "SEGMENT_TRUNCATED" : "SEGMENT_MISMATCH";
  return checkpointFailure(code, {
    field: "records",
    segment: ref.sequence,
    position: ref.first,
  });
}

function segmentCheckFailure(
  segment: VillageLogSegment,
  ref: VillageManifestSegment,
): VillageCheckpointError | null {
  const checked = checkVillageLogSegment(segment);
  if (!checked.ok) {
    const error = checked.error;
    return {
      ...error,
      ...(error.segment === undefined ? { segment: ref.sequence } : {}),
      ...(error.position === undefined ? { position: ref.first } : {}),
    };
  }
  if (segment.digest === ref.digest) return null;
  return checkpointFailure("SEGMENT_MISMATCH", {
    field: "digest",
    segment: ref.sequence,
    position: ref.first,
    expected: ref.digest,
    actual: segment.digest,
  });
}

/** First failure of one page against its manifest header, or null. */
export function segmentFailure(
  segment: VillageLogSegment,
  ref: VillageManifestSegment,
): VillageCheckpointError | null {
  return (
    segmentVersionFailure(segment, ref) ??
    segmentCountFailure(segment, ref) ??
    segmentCheckFailure(segment, ref)
  );
}

export function findSegment(
  segments: readonly VillageLogSegment[],
  sequence: number,
): VillageLogSegment | undefined {
  return segments.find((segment) => segment.sequence === sequence);
}

export function missingSegmentFailure(ref: VillageManifestSegment): VillageCheckpointError {
  return checkpointFailure("SEGMENT_MISSING", {
    field: "segment",
    segment: ref.sequence,
    position: ref.first,
  });
}

export function withIntact(
  error: VillageCheckpointError,
  intact: VillageIntactPrefix,
  segment?: number,
): VillageCheckpointError {
  const context = segment === undefined || error.segment !== undefined ? {} : { segment };
  return { ...error, ...context, lastIntact: intact };
}

/**
 * Inspects the confirmed manifest and every listed page. The first invalid
 * segment is named in `failure`, while `intact` keeps the last verified
 * chain root readable; pages not listed by the manifest are ignored.
 */
export function inspectVillageLog(
  manifest: VillageManifest,
  segments: readonly VillageLogSegment[],
): VillageLogInspection {
  const confirmed = checkVillageManifest(manifest);
  if (!confirmed.ok) {
    return { confirmed: false, intact: ORIGIN_INTACT, failure: confirmed.error };
  }
  let intact = ORIGIN_INTACT;
  for (const ref of manifest.segments) {
    const segment = findSegment(segments, ref.sequence);
    if (segment === undefined) {
      return {
        confirmed: true,
        intact,
        failure: withIntact(missingSegmentFailure(ref), intact),
      };
    }
    const failure = segmentFailure(segment, ref);
    if (failure !== null) {
      return { confirmed: true, intact, failure: withIntact(failure, intact, ref.sequence) };
    }
    intact = { segments: intact.segments + 1, records: ref.last, root: ref.digest };
  }
  return { confirmed: true, intact, failure: null };
}
