/**
 * Restore of a confirmed checkpoint and full replay of the village log
 * (ARQ-02). A restore trusts only the signed checkpoint and the confirmed
 * manifest, then verifies and replays the later pages one at a time; it never
 * reads the prefix pages. A full replay starts from the initial closed state
 * and verifies every page to the target. Both compare the recorded causal
 * evidence and return the first divergent record with the last intact root.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { hashState } from "../session/hash.ts";
import { nextWakeOf, normalizeAdvanceState } from "./advance-state.ts";
import type { VillageAdvanceRecord, VillageAdvanceState } from "./advance-types.ts";
import {
  VILLAGE_LOG_ORIGIN,
  type VillageCheckpoint,
  type VillageCheckpointError,
  type VillageIntactPrefix,
  type VillageLogSegment,
  type VillageManifest,
  type VillageManifestSegment,
  type VillageReplayRequest,
  type VillageReplayResult,
  type VillageRestoreRequest,
  type VillageRestoreResult,
} from "./checkpoint-types.ts";
import { checkpointFailure, describeVillageValue, sameVillageValue } from "./checkpoint-shared.ts";
import { checkVillageCheckpoint } from "./checkpoint-document.ts";
import { checkVillageManifest } from "./checkpoint-segment.ts";
import { replayLogRecord } from "./checkpoint-replay.ts";
import {
  findSegment,
  missingSegmentFailure,
  segmentFailure,
  withIntact,
} from "./checkpoint-log-verify.ts";

const ORIGIN_INTACT: VillageIntactPrefix = {
  segments: 0,
  records: 0,
  root: VILLAGE_LOG_ORIGIN,
};

interface ReplayRangeStart {
  readonly state: VillageAdvanceState;
  readonly intact: VillageIntactPrefix;
}

interface ReplaySegmentResult {
  readonly state: VillageAdvanceState;
  readonly history: readonly VillageAdvanceRecord[];
  readonly replayed: number;
  readonly intact: VillageIntactPrefix;
}

type ReplayRangeResult = ReplaySegmentResult;

function replaySegment(
  state: VillageAdvanceState,
  ref: VillageManifestSegment,
  segments: readonly VillageLogSegment[],
  intact: VillageIntactPrefix,
): Result<ReplaySegmentResult, VillageCheckpointError> {
  if (ref.previous !== intact.root) {
    return err(
      withIntact(
        checkpointFailure("SEGMENT_MISMATCH", {
          field: "previous",
          segment: ref.sequence,
          position: ref.first,
          expected: intact.root,
          actual: ref.previous,
        }),
        intact,
      ),
    );
  }
  const segment = findSegment(segments, ref.sequence);
  if (segment === undefined) return err(withIntact(missingSegmentFailure(ref), intact));
  const failure = segmentFailure(segment, ref);
  if (failure !== null) return err(withIntact(failure, intact, ref.sequence));
  return replayRecords(state, segment, ref, intact);
}

function replayRecords(
  state: VillageAdvanceState,
  segment: VillageLogSegment,
  ref: VillageManifestSegment,
  intact: VillageIntactPrefix,
): Result<ReplaySegmentResult, VillageCheckpointError> {
  let current = state;
  let history: VillageAdvanceRecord[] = [];
  let replayed = 0;
  for (const [index, record] of segment.records.entries()) {
    const step = replayLogRecord(current, record, ref.first + index);
    if (!step.ok) return err(withIntact(step.error, intact, ref.sequence));
    current = step.value.state;
    history = [...history, ...step.value.history];
    replayed += 1;
  }
  return ok({
    state: current,
    history,
    replayed,
    intact: { segments: intact.segments + 1, records: ref.last, root: ref.digest },
  });
}

function replayRange(
  start: ReplayRangeStart,
  refs: readonly VillageManifestSegment[],
  segments: readonly VillageLogSegment[],
): Result<ReplayRangeResult, VillageCheckpointError> {
  let current = start.state;
  let intact = start.intact;
  let history: VillageAdvanceRecord[] = [];
  let replayed = 0;
  for (const ref of refs) {
    const step = replaySegment(current, ref, segments, intact);
    if (!step.ok) return step;
    current = step.value.state;
    history = [...history, ...step.value.history];
    replayed += step.value.replayed;
    intact = step.value.intact;
  }
  return ok({ state: current, history, replayed, intact });
}

function manifestEnd(manifest: VillageManifest): number {
  return manifest.segments[manifest.segments.length - 1]?.last ?? 0;
}

function targetFailure(
  manifest: VillageManifest,
  target: number,
  minimum: number,
): VillageCheckpointError | null {
  const boundary = target === 0 || manifest.segments.some((segment) => segment.last === target);
  const valid =
    Number.isSafeInteger(target) &&
    target >= minimum &&
    target <= manifestEnd(manifest) &&
    boundary;
  return valid ? null : checkpointFailure("INVALID_TARGET", { field: "target" });
}

function positionState(
  checkpoint: VillageCheckpoint,
): Result<VillageAdvanceState, VillageCheckpointError> {
  const created = normalizeAdvanceState({
    instant: checkpoint.clock,
    transaction: checkpoint.transaction,
    agenda: checkpoint.agenda,
    counters: checkpoint.counters,
    paused: checkpoint.paused,
  });
  if (!created.ok) {
    return err(
      checkpointFailure("INVALID_CHECKPOINT", {
        field: "state",
        advance: created.error,
      }),
    );
  }
  return created;
}

function checkpointBoundary(
  checkpoint: VillageCheckpoint,
  manifest: VillageManifest,
): Result<number, VillageCheckpointError> {
  if (checkpoint.position.records === 0) {
    return checkpoint.position.root === VILLAGE_LOG_ORIGIN
      ? ok(-1)
      : err(checkpointFailure("CHECKPOINT_UNCONFIRMED", { field: "position.root" }));
  }
  const boundary = manifest.segments.findIndex(
    (segment) => segment.last === checkpoint.position.records,
  );
  if (boundary === -1 || manifest.segments[boundary]?.digest !== checkpoint.position.root) {
    return err(checkpointFailure("CHECKPOINT_UNCONFIRMED", { field: "position" }));
  }
  return ok(boundary);
}

function checkpointConfirmed(checkpoint: VillageCheckpoint, manifest: VillageManifest): boolean {
  return manifest.checkpoints.some(
    (ref) =>
      ref.position.records === checkpoint.position.records &&
      ref.position.root === checkpoint.position.root &&
      ref.signature === checkpoint.signature,
  );
}

function restoreFailure(
  checkpoint: VillageCheckpoint,
  manifest: VillageManifest,
): VillageCheckpointError | null {
  const checked = checkVillageCheckpoint(checkpoint);
  if (!checked.ok) return checked.error;
  if (checkpoint.campaign !== manifest.campaign) {
    return checkpointFailure("CHECKPOINT_UNCONFIRMED", { field: "campaign" });
  }
  if (!sameVillageValue(checkpoint.versions, manifest.versions)) {
    return checkpointFailure("VERSION_MISMATCH", {
      field: "versions",
      expected: describeVillageValue(manifest.versions),
      actual: describeVillageValue(checkpoint.versions),
    });
  }
  if (!checkpointConfirmed(checkpoint, manifest)) {
    return checkpointFailure("CHECKPOINT_UNCONFIRMED", { field: "manifest" });
  }
  return null;
}

interface RestoreStart {
  readonly state: VillageAdvanceState;
  readonly intact: VillageIntactPrefix;
  readonly refs: readonly VillageManifestSegment[];
  readonly target: number;
}

function restoreStart(
  request: VillageRestoreRequest,
): Result<RestoreStart, VillageCheckpointError> {
  const failure = restoreFailure(request.checkpoint, request.manifest);
  if (failure !== null) return err(failure);
  const boundary = checkpointBoundary(request.checkpoint, request.manifest);
  if (!boundary.ok) return boundary;
  const target = request.target ?? manifestEnd(request.manifest);
  const targetError = targetFailure(request.manifest, target, request.checkpoint.position.records);
  if (targetError !== null) return err(targetError);
  const state = positionState(request.checkpoint);
  if (!state.ok) return state;
  const refs = request.manifest.segments.filter(
    (segment) => segment.last > request.checkpoint.position.records && segment.last <= target,
  );
  return ok({
    state: state.value,
    intact: {
      segments: boundary.value + 1,
      records: request.checkpoint.position.records,
      root: request.checkpoint.position.root,
    },
    refs,
    target,
  });
}

function restoreResult(
  request: VillageRestoreRequest,
  start: RestoreStart,
  replay: ReplayRangeResult,
): VillageRestoreResult {
  return {
    state: replay.state,
    position: { records: start.target, root: replay.intact.root },
    hash: hashState(replay.state),
    nextWake: nextWakeOf(replay.state),
    history: replay.history,
    replayedRecords: replay.replayed,
    campaign: request.checkpoint.campaign,
    archive: request.checkpoint.archive,
  };
}

/**
 * Restores a confirmed checkpoint and replays only the pages after its
 * position up to the target (the manifest end by default). Each page and
 * record is verified and compared before the next one; the first divergence
 * returns that record position and keeps the last intact page root.
 */
export function restoreVillageCheckpoint(
  request: VillageRestoreRequest,
): Result<VillageRestoreResult, VillageCheckpointError> {
  const manifest = checkVillageManifest(request.manifest);
  if (!manifest.ok) return manifest;
  const start = restoreStart(request);
  if (!start.ok) return start;
  const replay = replayRange(start.value, start.value.refs, request.segments);
  if (!replay.ok) return replay;
  return ok(restoreResult(request, start.value, replay.value));
}

/**
 * Replays the confirmed log from the initial closed state to the target
 * (the manifest end by default): the complete reading that a restored
 * suffix is compared against.
 */
export function replayVillageHistory(
  request: VillageReplayRequest,
): Result<VillageReplayResult, VillageCheckpointError> {
  const manifest = checkVillageManifest(request.manifest);
  if (!manifest.ok) return manifest;
  const target = request.target ?? manifestEnd(request.manifest);
  const targetError = targetFailure(request.manifest, target, 0);
  if (targetError !== null) return err(targetError);
  const normalized = normalizeAdvanceState(request.initialState);
  if (!normalized.ok) {
    return err(
      checkpointFailure("INVALID_CHECKPOINT", {
        field: "initialState",
        advance: normalized.error,
      }),
    );
  }
  const refs = request.manifest.segments.filter((segment) => segment.last <= target);
  const range = replayRange(
    { state: normalized.value, intact: ORIGIN_INTACT },
    refs,
    request.segments,
  );
  if (!range.ok) return range;
  return ok({
    state: range.value.state,
    position: { records: target, root: range.value.intact.root },
    hash: hashState(range.value.state),
    nextWake: nextWakeOf(range.value.state),
    history: range.value.history,
    replayedRecords: range.value.replayed,
  });
}
