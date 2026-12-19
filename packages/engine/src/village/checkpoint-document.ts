/**
 * Capture and semantic check of the versioned checkpoint snapshot (ARQ-02).
 * A checkpoint is captured from one normalized closed advance state at a log
 * position; its archive frontier and versions are recorded beside the state,
 * and its canonical signature covers the whole body. Expected failures are
 * values and leave the document untouched.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { createVillageAdvanceState } from "./advance.ts";
import {
  CHECKPOINT_FORMAT_VERSION,
  type VillageCheckpoint,
  type VillageCheckpointBody,
  type VillageCheckpointError,
  type VillageCheckpointInput,
} from "./checkpoint-types.ts";
import {
  checkVillageFormatVersions,
  checkpointFailure,
  currentVillageFormatVersions,
  isDigest,
  isSafeNonNegative,
} from "./checkpoint-shared.ts";
import { villageCheckpointSignature } from "./checkpoint-signatures.ts";
import {
  archivePositionFailure,
  checkpointStateFailure,
  invalidAdvanceStateFailure,
  positionFailure,
} from "./checkpoint-validate.ts";

function checkpointHeaderFailure(checkpoint: VillageCheckpoint): VillageCheckpointError | null {
  if (checkpoint.formatVersion !== CHECKPOINT_FORMAT_VERSION) {
    return checkpointFailure("UNSUPPORTED_CHECKPOINT_VERSION", {
      version: checkpoint.formatVersion,
    });
  }
  if (!isSafeNonNegative(checkpoint.campaign)) {
    return checkpointFailure("INVALID_CHECKPOINT", { field: "campaign" });
  }
  const versions = checkVillageFormatVersions(checkpoint.versions);
  if (versions !== null) return versions;
  return positionFailure(checkpoint.position) ?? archivePositionFailure(checkpoint.archive);
}

function checkpointSignatureFailure(checkpoint: VillageCheckpoint): VillageCheckpointError | null {
  const { signature, ...body } = checkpoint;
  const expected = villageCheckpointSignature(body);
  if (isDigest(signature) && signature === expected) return null;
  return checkpointFailure("CHECKPOINT_UNCONFIRMED", {
    field: "signature",
    expected,
    actual: signature,
  });
}

/**
 * Validates one checkpoint: version policy, archive/log position, canonical
 * closed state and the canonical signature over its body.
 */
export function checkVillageCheckpoint(
  checkpoint: VillageCheckpoint,
): Result<VillageCheckpoint, VillageCheckpointError> {
  const header = checkpointHeaderFailure(checkpoint);
  if (header !== null) return err(header);
  const state = checkpointStateFailure(checkpoint);
  if (state !== null) return err(state);
  const signature = checkpointSignatureFailure(checkpoint);
  if (signature !== null) return err(signature);
  return ok(checkpoint);
}

/**
 * Captures a checkpoint from a closed advance state at a log position. The
 * state is normalized before capture and the versions are the running
 * engine's exact versions.
 */
export function captureVillageCheckpoint(
  input: VillageCheckpointInput,
): Result<VillageCheckpoint, VillageCheckpointError> {
  const created = createVillageAdvanceState({
    instant: input.state.instant,
    transaction: input.state.transaction,
    agenda: input.state.agenda,
    counters: input.state.counters,
    paused: input.state.paused,
  });
  if (!created.ok) return err(invalidAdvanceStateFailure(created.error));
  const body: VillageCheckpointBody = {
    formatVersion: CHECKPOINT_FORMAT_VERSION,
    campaign: input.campaign,
    clock: created.value.instant,
    transaction: created.value.transaction,
    agenda: created.value.agenda,
    counters: created.value.counters,
    paused: created.value.paused,
    position: input.position,
    archive: input.archive,
    versions: currentVillageFormatVersions(),
  };
  return checkVillageCheckpoint({
    ...body,
    signature: villageCheckpointSignature(body),
  });
}
