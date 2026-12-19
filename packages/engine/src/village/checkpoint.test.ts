import { describe, expect, it } from "vitest";

import { hashState } from "../session/hash.ts";
import {
  decodeVillageCheckpoint,
  decodeVillageLogSegment,
  decodeVillageManifest,
  encodeVillageCheckpoint,
  encodeVillageLogSegment,
  encodeVillageManifest,
  currentVillageFormatVersions,
  inspectVillageLog,
  parseVillageCheckpoint,
  parseVillageLogSegment,
  parseVillageManifest,
  restoreVillageCheckpoint,
  villageCheckpointSignature,
  CHECKPOINT_FORMAT_VERSION,
  VILLAGE_LOG_ORIGIN,
  type VillageLogSegment,
} from "./checkpoint.ts";
import {
  archivePosition,
  archiveWithWrongStateHash,
  birthdayInstant,
  buildCheckpointScenario,
  cancelledMarkers,
  checkpointBody,
  checkpointWithVersion,
  checkpointWithoutAgenda,
  checkpointWithoutVersions,
  continueToDay30,
  countersOf,
  day15Instant,
  drawReceiptCount,
  latestDrawReceipt,
  manifestWithVersion,
  must,
  mustError,
  nextCheckpointVersion,
  nextLogVersion,
  pendingEventIds,
  processedEventIds,
  processedInstantsFor,
  replayFromOrigin,
  reservationCount,
  restoreDay15,
  segmentWithVersion,
  segmentsWithCorruptRecord,
  stateAfter,
  truncatedLastSegment,
} from "../../test/support/village-checkpoints.ts";

describe("village checkpoints (ARQ-02)", () => {
  it("given a campaign checkpoint before a birthday when replaying and restoring then both close the birthday at the same state", () => {
    const scenario = buildCheckpointScenario();

    const full = must(replayFromOrigin(scenario));
    const restored = must(restoreDay15(scenario));

    expect(restored.state).toEqual(full.state);
    expect(hashState(restored.state)).toBe(hashState(full.state));
    expect(hashState(restored.state)).toBe(hashState(stateAfter(scenario, 5)));
    expect(restored.position).toEqual(full.position);
    expect(restored.nextWake).toEqual(full.nextWake);
    expect(processedEventIds(restored.history)).toContain(1);
    expect(processedInstantsFor(restored.history, 1)).toEqual([birthdayInstant()]);
  });

  it("given a checkpoint on day 15 when opening it then clock, agenda, cancellation, counters, reservation and draws are captured", () => {
    const scenario = buildCheckpointScenario();
    const checkpoint = scenario.day15;

    expect(checkpoint.clock).toBe(day15Instant());
    expect(checkpoint.paused).toBe(false);
    expect(pendingEventIds(checkpoint)).toEqual([2, 3, 1, 8, 9]);
    expect(cancelledMarkers(checkpoint)).toEqual([{ eventId: 4, revision: 1 }]);
    expect(countersOf(checkpoint)).toEqual([
      { id: 1, level: 555_438, remainder: 6 },
      { id: 2, level: 21_605, remainder: 7 },
    ]);
    expect(reservationCount(checkpoint)).toBe(1);
    expect(drawReceiptCount(stateAfter(scenario, 1))).toBe(1);
    expect(checkpoint.transaction.draws.receipts[0]?.address).toMatchObject({
      domain: "TIE_BREAK",
      purpose: 1,
      entity: 6,
      instant: 863_999,
      cause: 0,
      position: 0,
    });
    expect(checkpoint.versions).toEqual(currentVillageFormatVersions());
    expect(checkpoint.position).toEqual({
      records: 1,
      root: scenario.segments[0]?.digest,
    });
    expect(checkpoint.archive).toEqual(archivePosition());
    expect(checkpoint.signature).toBe(villageCheckpointSignature(checkpointBody(checkpoint)));
    expect(scenario.paused.paused).toBe(true);
  });

  it("given the restored checkpoint when the campaign continues to the next choice then the next draw and final hash match", () => {
    const scenario = buildCheckpointScenario();

    const full = must(replayFromOrigin(scenario));
    const restored = must(restoreDay15(scenario));
    const continuedFull = continueToDay30(full.state, scenario.rule);
    const continuedRestored = continueToDay30(restored.state, scenario.rule);

    expect(hashState(continuedRestored)).toBe(hashState(continuedFull));
    expect(drawReceiptCount(continuedRestored)).toBe(2);
    expect(latestDrawReceipt(continuedRestored)).toEqual(latestDrawReceipt(continuedFull));
  });

  it("given a paused checkpoint when restoring the suffix then pause and resume replay exactly", () => {
    const scenario = buildCheckpointScenario();

    const restored = must(
      restoreVillageCheckpoint({
        manifest: scenario.manifest,
        checkpoint: scenario.paused,
        segments: scenario.segments,
      }),
    );

    expect(scenario.paused.paused).toBe(true);
    expect(restored.state).toEqual(scenario.states[5]);
    expect(restored.state.paused).toBe(false);
  });

  it("given a confirmed manifest when a segment is corrupted then inspection names the first invalid segment and keeps the last intact root", () => {
    const scenario = buildCheckpointScenario();
    const corrupted = segmentsWithCorruptRecord(scenario);

    const inspection = inspectVillageLog(scenario.manifest, corrupted);
    const restored = restoreDay15(scenario, corrupted);

    expect(must(parseVillageManifest(scenario.manifest))).toEqual(scenario.manifest);
    expect(inspection.confirmed).toBe(true);
    expect(inspection.failure).toMatchObject({
      code: "SEGMENT_MISMATCH",
      segment: 1,
      lastIntact: { records: 1, root: scenario.segments[0]?.digest },
    });
    expect(inspection.intact).toEqual({
      segments: 1,
      records: 1,
      root: scenario.segments[0]?.digest,
    });
    expect(inspection.intact.root).toBe(scenario.segments[0]?.digest);
    expect(mustError(restored)).toMatchObject({
      code: "SEGMENT_MISMATCH",
      segment: 1,
      lastIntact: { records: 1, root: scenario.segments[0]?.digest },
    });
  });

  it("given a log saved on day 15 when the last block is truncated in one copy and a version is changed in another then both are refused and the last intact root stays readable", () => {
    const scenario = buildCheckpointScenario();
    const truncated = truncatedLastSegment(scenario);

    const inspection = inspectVillageLog(scenario.manifest, truncated);
    const restore = restoreDay15(scenario, truncated);
    const versioned = parseVillageCheckpoint(
      checkpointWithVersion(scenario.day15, nextCheckpointVersion()),
    );
    const segmentVersion = parseVillageLogSegment(
      segmentWithVersion(scenario.segments[2] as VillageLogSegment, nextLogVersion()),
    );

    expect(scenario.day15.clock).toBe(day15Instant());
    expect(inspection.failure).toMatchObject({
      code: "SEGMENT_TRUNCATED",
      segment: 2,
      lastIntact: { records: 3, root: scenario.segments[1]?.digest },
    });
    expect(inspection.intact.root).toBe(scenario.segments[1]?.digest);
    expect(mustError(restore)).toMatchObject({
      code: "SEGMENT_TRUNCATED",
      segment: 2,
      lastIntact: { records: 3, root: scenario.segments[1]?.digest },
    });
    expect(mustError(versioned)).toMatchObject({
      code: "UNSUPPORTED_CHECKPOINT_VERSION",
      version: CHECKPOINT_FORMAT_VERSION + 1,
    });
    expect(mustError(segmentVersion)).toMatchObject({
      code: "UNSUPPORTED_LOG_VERSION",
      version: nextLogVersion(),
    });
  });

  it("given unknown versions when opening the checkpoint, the segment or the manifest then each is refused before use", () => {
    const scenario = buildCheckpointScenario();

    expect(
      mustError(parseVillageCheckpoint(checkpointWithVersion(scenario.day15, 99))),
    ).toMatchObject({ code: "UNSUPPORTED_CHECKPOINT_VERSION", version: 99 });
    expect(
      mustError(
        parseVillageLogSegment(segmentWithVersion(scenario.segments[0] as VillageLogSegment, 99)),
      ),
    ).toMatchObject({ code: "UNSUPPORTED_LOG_VERSION", version: 99 });
    expect(
      mustError(parseVillageManifest(manifestWithVersion(scenario.manifest, 99))),
    ).toMatchObject({ code: "UNSUPPORTED_MANIFEST_VERSION", version: 99 });
  });

  it("given a checkpoint missing its agenda or its versions when parsing then it is refused as incomplete", () => {
    const scenario = buildCheckpointScenario();

    expect(
      mustError(parseVillageCheckpoint(checkpointWithoutAgenda(scenario.day15))),
    ).toMatchObject({
      code: "INCOMPLETE_CHECKPOINT",
      field: "agenda",
    });
    expect(
      mustError(parseVillageCheckpoint(checkpointWithoutVersions(scenario.day15))),
    ).toMatchObject({ code: "INCOMPLETE_CHECKPOINT", field: "versions" });
  });

  it("given a log re-sealed with a wrong state hash when restoring then the first divergent record is reported", () => {
    const scenario = buildCheckpointScenario();
    const tampered = archiveWithWrongStateHash(scenario);

    const inspection = inspectVillageLog(tampered.manifest, tampered.segments);
    const restored = restoreVillageCheckpoint({
      manifest: tampered.manifest,
      checkpoint: scenario.day15,
      segments: tampered.segments,
    });

    expect(inspection.failure).toBeNull();
    expect(mustError(restored)).toMatchObject({
      code: "REPLAY_DIVERGENCE",
      position: 2,
      field: "stateHash",
      segment: 1,
      lastIntact: { records: 1, root: scenario.segments[0]?.digest },
    });
  });

  it("given valid documents when encoding and decoding the canonical text then they round-trip and keep their signatures", () => {
    const scenario = buildCheckpointScenario();
    const segment = scenario.segments[0] as VillageLogSegment;

    expect(must(decodeVillageCheckpoint(must(encodeVillageCheckpoint(scenario.day15))))).toEqual(
      scenario.day15,
    );
    expect(must(decodeVillageLogSegment(must(encodeVillageLogSegment(segment))))).toEqual(segment);
    expect(must(decodeVillageManifest(must(encodeVillageManifest(scenario.manifest))))).toEqual(
      scenario.manifest,
    );
    expect(VILLAGE_LOG_ORIGIN).toHaveLength(16);
  });
});
