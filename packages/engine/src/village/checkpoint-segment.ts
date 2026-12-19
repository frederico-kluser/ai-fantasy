/**
 * Sealed replay-log pages and the confirmed manifest of a campaign log
 * (ARQ-02). A page has a version, dense record interval, chain previous and a
 * canonical digest; a manifest lists the page headers and checkpoint references
 * under one campaign and exact versions, with a canonical confirmation. A
 * wrong digest, interval or confirmation is a typed failure, never a partial
 * manifest.
 */
import { err, ok, type Result } from "../domain/result.ts";
import {
  VILLAGE_LOG_FORMAT_VERSION,
  VILLAGE_LOG_ORIGIN,
  VILLAGE_MANIFEST_FORMAT_VERSION,
  VILLAGE_SEGMENT_MAX_RECORDS,
  type VillageCampaignId,
  type VillageCheckpoint,
  type VillageCheckpointError,
  type VillageCheckpointRef,
  type VillageLogSegment,
  type VillageLogSegmentBody,
  type VillageManifest,
  type VillageManifestBody,
  type VillageManifestInput,
  type VillageManifestSegment,
  type VillageSegmentInput,
} from "./checkpoint-types.ts";
import {
  checkVillageFormatVersions,
  checkpointFailure,
  currentVillageFormatVersions,
  isDigest,
  isSafeNonNegative,
  isSafePositive,
} from "./checkpoint-shared.ts";
import { checkVillageCheckpoint } from "./checkpoint-document.ts";
import { villageManifestSignature, villageSegmentDigest } from "./checkpoint-signatures.ts";
import { orderedBy } from "./checkpoint-validate.ts";

function compareNumbers(first: number, second: number): number {
  return first === second ? 0 : first < second ? -1 : 1;
}

function compareStrings(first: string, second: string): number {
  return first === second ? 0 : first < second ? -1 : 1;
}

function segmentShapeFailure(segment: VillageLogSegment): VillageCheckpointError | null {
  if (!isSafeNonNegative(segment.sequence)) {
    return checkpointFailure("INVALID_LOG_SEGMENT", { field: "sequence" });
  }
  if (!isSafePositive(segment.first)) {
    return checkpointFailure("INVALID_LOG_SEGMENT", { field: "first" });
  }
  if (!isDigest(segment.previous)) {
    return checkpointFailure("INVALID_LOG_SEGMENT", { field: "previous" });
  }
  if (segment.records.length < 1 || segment.records.length > VILLAGE_SEGMENT_MAX_RECORDS) {
    return checkpointFailure("INVALID_LOG_SEGMENT", { field: "records" });
  }
  if (segment.records.some((record) => !isDigest(record.stateHash))) {
    return checkpointFailure("INVALID_LOG_SEGMENT", { field: "records" });
  }
  return null;
}

function segmentIntervalFailure(segment: VillageLogSegment): VillageCheckpointError | null {
  const expectedLast = segment.first + segment.records.length - 1;
  if (!Number.isSafeInteger(expectedLast) || !isSafePositive(segment.last)) {
    return checkpointFailure("INVALID_LOG_SEGMENT", { field: "last" });
  }
  if (segment.last === expectedLast) return null;
  return segment.last > expectedLast
    ? checkpointFailure("SEGMENT_TRUNCATED", { segment: segment.sequence, field: "records" })
    : checkpointFailure("SEGMENT_MISMATCH", { segment: segment.sequence, field: "last" });
}

function segmentDigestFailure(segment: VillageLogSegment): VillageCheckpointError | null {
  const computed = villageSegmentDigest({
    formatVersion: segment.formatVersion,
    sequence: segment.sequence,
    first: segment.first,
    last: segment.last,
    previous: segment.previous,
    records: segment.records,
  });
  if (isDigest(segment.digest) && segment.digest === computed) return null;
  return checkpointFailure("SEGMENT_MISMATCH", {
    segment: segment.sequence,
    field: "digest",
    expected: computed,
    actual: segment.digest,
  });
}

/**
 * Validates one sealed page: interval, chain previous, record count, canonical
 * digest and the version of the segment document.
 */
export function checkVillageLogSegment(
  segment: VillageLogSegment,
): Result<VillageLogSegment, VillageCheckpointError> {
  if (segment.formatVersion !== VILLAGE_LOG_FORMAT_VERSION) {
    return err(checkpointFailure("UNSUPPORTED_LOG_VERSION", { version: segment.formatVersion }));
  }
  const failure =
    segmentShapeFailure(segment) ??
    segmentIntervalFailure(segment) ??
    segmentDigestFailure(segment);
  return failure === null ? ok(segment) : err(failure);
}

/** Seals a new page, computing its range end and canonical digest. */
export function sealVillageLogSegment(
  input: VillageSegmentInput,
): Result<VillageLogSegment, VillageCheckpointError> {
  if (input.records.length < 1 || input.records.length > VILLAGE_SEGMENT_MAX_RECORDS) {
    return err(checkpointFailure("INVALID_LOG_SEGMENT", { field: "records" }));
  }
  const last = input.first + input.records.length - 1;
  if (!isSafePositive(input.first) || !Number.isSafeInteger(last)) {
    return err(checkpointFailure("INVALID_LOG_SEGMENT", { field: "first" }));
  }
  const body: VillageLogSegmentBody = {
    formatVersion: VILLAGE_LOG_FORMAT_VERSION,
    sequence: input.sequence,
    first: input.first,
    last,
    previous: input.previous,
    records: input.records,
  };
  return checkVillageLogSegment({ ...body, digest: villageSegmentDigest(body) });
}

function compareCheckpointRefs(first: VillageCheckpointRef, second: VillageCheckpointRef): number {
  return (
    compareNumbers(first.position.records, second.position.records) ||
    compareStrings(first.position.root, second.position.root) ||
    compareStrings(first.signature, second.signature)
  );
}

interface SegmentExpectation {
  readonly index: number;
  readonly first: number;
  readonly previous: string;
}

function segmentRefFailure(
  segment: VillageLogSegment,
  expected: SegmentExpectation,
): VillageCheckpointError | null {
  if (segment.sequence !== expected.index) {
    return checkpointFailure("SEGMENT_MISMATCH", {
      segment: segment.sequence,
      field: "sequence",
    });
  }
  if (segment.first !== expected.first) {
    return checkpointFailure("SEGMENT_MISMATCH", {
      segment: segment.sequence,
      field: "first",
      expected: String(expected.first),
      actual: String(segment.first),
    });
  }
  if (segment.previous !== expected.previous) {
    return checkpointFailure("SEGMENT_MISMATCH", {
      segment: segment.sequence,
      field: "previous",
      expected: expected.previous,
      actual: segment.previous,
    });
  }
  return null;
}

function segmentRefsOf(
  segments: readonly VillageLogSegment[],
): Result<readonly VillageManifestSegment[], VillageCheckpointError> {
  const ordered = [...segments].sort((first, second) =>
    compareNumbers(first.sequence, second.sequence),
  );
  const refs: VillageManifestSegment[] = [];
  let expectedFirst = 1;
  let previous = VILLAGE_LOG_ORIGIN;
  for (const [index, segment] of ordered.entries()) {
    const checked = checkVillageLogSegment(segment);
    if (!checked.ok) return checked;
    const mismatch = segmentRefFailure(segment, { index, first: expectedFirst, previous });
    if (mismatch !== null) return err(mismatch);
    refs.push({
      sequence: segment.sequence,
      first: segment.first,
      last: segment.last,
      previous: segment.previous,
      digest: segment.digest,
    });
    expectedFirst = segment.last + 1;
    previous = segment.digest;
  }
  return ok(refs);
}

function checkpointRefFailure(
  checkpoint: VillageCheckpoint,
  campaign: VillageCampaignId,
  refs: readonly VillageManifestSegment[],
): VillageCheckpointError | null {
  const checked = checkVillageCheckpoint(checkpoint);
  if (!checked.ok) return checked.error;
  if (checkpoint.campaign !== campaign) {
    return checkpointFailure("CHECKPOINT_UNCONFIRMED", { field: "campaign" });
  }
  const { records, root } = checkpoint.position;
  if (records === 0) {
    return root === VILLAGE_LOG_ORIGIN
      ? null
      : checkpointFailure("CHECKPOINT_UNCONFIRMED", { field: "position.root" });
  }
  const boundary = refs.find((ref) => ref.last === records);
  if (boundary === undefined || boundary.digest !== root) {
    return checkpointFailure("CHECKPOINT_UNCONFIRMED", { field: "position" });
  }
  return null;
}

/**
 * Confirms a manifest from sealed segments and signed checkpoints of one
 * campaign. The root is the segment chain head and the confirmation covers
 * the manifest body; both become immutable values for this revision.
 */
export function confirmVillageManifest(
  input: VillageManifestInput,
): Result<VillageManifest, VillageCheckpointError> {
  if (!isSafeNonNegative(input.campaign)) {
    return err(checkpointFailure("INVALID_MANIFEST", { field: "campaign" }));
  }
  const refs = segmentRefsOf(input.segments);
  if (!refs.ok) return refs;
  const root = refs.value[refs.value.length - 1]?.digest ?? VILLAGE_LOG_ORIGIN;
  const checkpointRefs: VillageCheckpointRef[] = [];
  for (const checkpoint of input.checkpoints) {
    const failure = checkpointRefFailure(checkpoint, input.campaign, refs.value);
    if (failure !== null) return err(failure);
    checkpointRefs.push({ position: checkpoint.position, signature: checkpoint.signature });
  }
  checkpointRefs.sort(compareCheckpointRefs);
  const body: VillageManifestBody = {
    formatVersion: VILLAGE_MANIFEST_FORMAT_VERSION,
    campaign: input.campaign,
    versions: currentVillageFormatVersions(),
    checkpoints: checkpointRefs,
    segments: refs.value,
    root,
  };
  return ok({ ...body, confirmation: villageManifestSignature(body) });
}

function manifestSegmentsFailure(segments: readonly VillageManifestSegment[]): string | null {
  let expectedFirst = 1;
  let previous = VILLAGE_LOG_ORIGIN;
  for (const [index, segment] of segments.entries()) {
    const ordered =
      segment.sequence === index &&
      segment.first === expectedFirst &&
      segment.last >= segment.first &&
      segment.previous === previous &&
      isDigest(segment.previous) &&
      isDigest(segment.digest);
    if (!ordered) return "segments";
    expectedFirst = segment.last + 1;
    previous = segment.digest;
  }
  return null;
}

function manifestCheckpointsFailure(
  checkpoints: readonly VillageCheckpointRef[],
  segments: readonly VillageManifestSegment[],
): string | null {
  for (const ref of checkpoints) {
    const origin = ref.position.records === 0 && ref.position.root === VILLAGE_LOG_ORIGIN;
    const boundary = segments.some(
      (segment) => segment.last === ref.position.records && segment.digest === ref.position.root,
    );
    if ((!origin && !boundary) || !isDigest(ref.signature)) return "checkpoints";
  }
  return orderedBy(checkpoints, compareCheckpointRefs, true) ? null : "checkpoints";
}

function manifestHeaderFailure(manifest: VillageManifest): VillageCheckpointError | null {
  if (manifest.formatVersion !== VILLAGE_MANIFEST_FORMAT_VERSION) {
    return checkpointFailure("UNSUPPORTED_MANIFEST_VERSION", {
      version: manifest.formatVersion,
    });
  }
  if (!isSafeNonNegative(manifest.campaign)) {
    return checkpointFailure("INVALID_MANIFEST", { field: "campaign" });
  }
  return checkVillageFormatVersions(manifest.versions);
}

function manifestContentFailure(manifest: VillageManifest): VillageCheckpointError | null {
  const segmentsField = manifestSegmentsFailure(manifest.segments);
  if (segmentsField !== null) {
    return checkpointFailure("INVALID_MANIFEST", { field: segmentsField });
  }
  const expectedRoot =
    manifest.segments[manifest.segments.length - 1]?.digest ?? VILLAGE_LOG_ORIGIN;
  if (manifest.root !== expectedRoot || !isDigest(manifest.root)) {
    return checkpointFailure("INVALID_MANIFEST", { field: "root" });
  }
  const checkpointsField = manifestCheckpointsFailure(manifest.checkpoints, manifest.segments);
  return checkpointsField === null
    ? null
    : checkpointFailure("INVALID_MANIFEST", { field: checkpointsField });
}

function manifestConfirmationFailure(manifest: VillageManifest): VillageCheckpointError | null {
  const { confirmation, ...body } = manifest;
  const expected = villageManifestSignature(body);
  if (isDigest(confirmation) && confirmation === expected) return null;
  return checkpointFailure("MANIFEST_UNCONFIRMED", {
    field: "confirmation",
    expected,
    actual: confirmation,
  });
}

/**
 * Validates a confirmed manifest: versions, chain continuity, boundary of each
 * checkpoint reference, chain root and canonical confirmation.
 */
export function checkVillageManifest(
  manifest: VillageManifest,
): Result<VillageManifest, VillageCheckpointError> {
  const failure =
    manifestHeaderFailure(manifest) ??
    manifestContentFailure(manifest) ??
    manifestConfirmationFailure(manifest);
  return failure === null ? ok(manifest) : err(failure);
}
