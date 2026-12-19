/**
 * Full reading, restores and evidence rows of the ARQ-02 example archive. The
 * full reading replays every page from the initial state; the two restores
 * start from the day-15 and paused checkpoints and read only their later
 * pages. All three continue to the pending day-30 pair and must produce the
 * same hash and next draw.
 */
import { isDeepStrictEqual } from "node:util";

import {
  hashState,
  replayVillageHistory,
  restoreVillageCheckpoint,
  type DrawReceipt,
  type VillageAdvanceRecord,
  type VillageAdvanceState,
  type VillageCampaignId,
  type VillageCheckpoint,
  type VillageLogSegment,
  type VillageManifest,
  type VillageReplayResult,
  type VillageRestoreResult,
} from "@ai-fantasy/engine";

import {
  buildExampleDocuments,
  CAMPAIGN,
  continueToDay30,
  must,
  type ExampleDocuments,
} from "./village-checkpoints-scenario.ts";

export interface CheckpointSummaryRow {
  readonly name: string;
  readonly records: number;
  readonly pages: number;
  readonly processed: number;
  readonly effects: number;
  readonly receipts: number;
  readonly draws: number;
  readonly hash: string;
  readonly nextDraw: string;
  readonly parity: boolean;
}

export interface CheckpointExample {
  readonly campaign: VillageCampaignId;
  readonly manifest: VillageManifest;
  readonly day15: VillageCheckpoint;
  readonly paused: VillageCheckpoint;
  readonly segments: readonly VillageLogSegment[];
  readonly full: VillageReplayResult;
  readonly restored: VillageRestoreResult;
  readonly pausedRestored: VillageRestoreResult;
  readonly continuedFull: VillageAdvanceState;
  readonly continuedRestored: VillageAdvanceState;
  readonly continuedPaused: VillageAdvanceState;
  readonly rows: readonly CheckpointSummaryRow[];
}

interface ReplayBundle {
  readonly full: VillageReplayResult;
  readonly restored: VillageRestoreResult;
  readonly pausedRestored: VillageRestoreResult;
  readonly continuedFull: VillageAdvanceState;
  readonly continuedRestored: VillageAdvanceState;
  readonly continuedPaused: VillageAdvanceState;
}

function countOf(
  history: readonly VillageAdvanceRecord[],
  pick: (record: VillageAdvanceRecord) => readonly unknown[],
): number {
  return history.reduce((total, record) => total + pick(record).length, 0);
}

function drawLabel(receipt: DrawReceipt | undefined): string {
  if (receipt === undefined) return "none";
  const { address } = receipt;
  return `${address.domain}:${String(address.purpose)}:${String(address.entity)}:${String(address.instant)}:${String(address.position)}`;
}

function latestDraw(state: VillageAdvanceState): DrawReceipt | undefined {
  const receipts = state.transaction.draws.receipts;
  return receipts[receipts.length - 1];
}

interface RowInput {
  readonly name: string;
  readonly replay: VillageReplayResult;
  readonly continued: VillageAdvanceState;
  readonly reference: VillageReplayResult;
  readonly referenceContinued: VillageAdvanceState;
  readonly pages: number;
}

function rowOf(input: RowInput): CheckpointSummaryRow {
  const { name, replay, continued, reference, referenceContinued, pages } = input;
  return {
    name,
    records: replay.replayedRecords,
    pages,
    processed: countOf(replay.history, (record) => record.processed),
    effects: countOf(replay.history, (record) => record.effects),
    receipts: countOf(replay.history, (record) => record.issued),
    draws: countOf(replay.history, (record) => record.draws),
    hash: replay.hash,
    nextDraw: drawLabel(latestDraw(continued)),
    parity:
      replay.hash === reference.hash &&
      hashState(continued) === hashState(referenceContinued) &&
      isDeepStrictEqual(latestDraw(continued), latestDraw(referenceContinued)),
  };
}

function replayDocuments(docs: ExampleDocuments): ReplayBundle {
  const full = must(
    replayVillageHistory({
      initialState: docs.initial,
      manifest: docs.manifest,
      segments: docs.segments,
    }),
  );
  const restored = must(
    restoreVillageCheckpoint({
      manifest: docs.manifest,
      checkpoint: docs.day15,
      segments: docs.segments,
    }),
  );
  const pausedRestored = must(
    restoreVillageCheckpoint({
      manifest: docs.manifest,
      checkpoint: docs.paused,
      segments: docs.segments,
    }),
  );
  return {
    full,
    restored,
    pausedRestored,
    continuedFull: continueToDay30(full.state),
    continuedRestored: continueToDay30(restored.state),
    continuedPaused: continueToDay30(pausedRestored.state),
  };
}

function rowsOf(docs: ExampleDocuments, replay: ReplayBundle): readonly CheckpointSummaryRow[] {
  const { full, restored, pausedRestored, continuedFull, continuedRestored, continuedPaused } =
    replay;
  const pages = docs.segments.length;
  return [
    rowOf({
      name: "full-reading",
      replay: full,
      continued: continuedFull,
      reference: full,
      referenceContinued: continuedFull,
      pages,
    }),
    rowOf({
      name: "day-15-restore",
      replay: restored,
      continued: continuedRestored,
      reference: full,
      referenceContinued: continuedFull,
      pages: pages - 1,
    }),
    rowOf({
      name: "paused-restore",
      replay: pausedRestored,
      continued: continuedPaused,
      reference: full,
      referenceContinued: continuedFull,
      pages: pages - 2,
    }),
  ];
}

export function buildCheckpointExample(): CheckpointExample {
  const docs = buildExampleDocuments();
  const replay = replayDocuments(docs);
  return {
    campaign: CAMPAIGN,
    manifest: docs.manifest,
    day15: docs.day15,
    paused: docs.paused,
    segments: docs.segments,
    ...replay,
    rows: rowsOf(docs, replay),
  };
}
