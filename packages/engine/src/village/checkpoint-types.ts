/**
 * Public values of the versioned village checkpoint, replay log and confirmed
 * manifest (village.md §3.1 and §8, ADR 0041, ARQ-02). A checkpoint captures a
 * closed advance state at a log position: clock, logical agenda and
 * cancellations, passive counters with their division remainders, transaction
 * reservations, receipts, effects and draw ledger, archive frontier, versions
 * and chain root. The log records replayable commands and their expected
 * causal evidence; segments chain by canonical digest under one confirmed
 * manifest. Every value is validated data before use and no I/O enters here.
 */
import { hashState } from "../session/hash.ts";
import type { Instant } from "./calendar.ts";
import type {
  PassiveCounter,
  VillageAdvanceError,
  VillageAdvanceOutcome,
  VillageAdvanceRecord,
  VillageAdvanceState,
  VillageAdvanceWake,
  VillageDecision,
} from "./advance-types.ts";
import type { ScheduleAgenda, ScheduleEntry } from "./schedule.ts";
import type { TransactionState } from "./transaction-types.ts";

/** Version of the checkpoint document and its canonical signature. */
export const CHECKPOINT_FORMAT_VERSION = 1;

/** Version of one replay-log segment document. */
export const VILLAGE_LOG_FORMAT_VERSION = 1;

/** Version of the confirmed manifest document. */
export const VILLAGE_MANIFEST_FORMAT_VERSION = 1;

/** Maximum number of replay records in one page (segment). */
export const VILLAGE_SEGMENT_MAX_RECORDS = 64;

/** Canonical chain root before the first segment of a campaign log. */
export const VILLAGE_LOG_ORIGIN = hashState({
  kind: "village-log-origin",
  formatVersion: VILLAGE_LOG_FORMAT_VERSION,
});

/** Stable identity of the campaign that owns a checkpoint or manifest. */
export type VillageCampaignId = number & { readonly __brand: "VillageCampaignId" };

/** Versions fixed by a checkpoint and by the manifest that confirms its log. */
export interface VillageFormatVersions {
  readonly engine: string;
  readonly archive: number;
  readonly draws: number;
  readonly log: number;
}

/** Position in the replay log: records applied and the chain root there. */
export interface VillageLogPosition {
  readonly records: number;
  readonly root: string;
}

/** Dense frontier of the canonical archive paired with a checkpoint. */
export interface VillageArchivePosition {
  readonly nextFact: number;
  readonly nextNews: number;
  readonly diagnostics: number;
}

/** Versioned snapshot of a closed village campaign state. */
export interface VillageCheckpoint {
  readonly formatVersion: number;
  readonly campaign: VillageCampaignId;
  /** Closed clock instant, equal to the transaction instant. */
  readonly clock: Instant;
  readonly transaction: TransactionState;
  /** Logical agenda with both pending entries and cancellation markers. */
  readonly agenda: ScheduleAgenda;
  /** Passive counters, including each division remainder, ordered by id. */
  readonly counters: readonly PassiveCounter[];
  readonly paused: boolean;
  /** Log position this snapshot closes. */
  readonly position: VillageLogPosition;
  /** Archive frontier at this snapshot; archive contents stay in ARQ-01. */
  readonly archive: VillageArchivePosition;
  readonly versions: VillageFormatVersions;
  /** Canonical signature over the body without this field. */
  readonly signature: string;
}

/** Checkpoint body that the canonical signature covers. */
export type VillageCheckpointBody = Omit<VillageCheckpoint, "signature">;

/** Values that capture a checkpoint from one closed advance state. */
export interface VillageCheckpointInput {
  readonly campaign: VillageCampaignId;
  readonly state: VillageAdvanceState;
  readonly position: VillageLogPosition;
  readonly archive: VillageArchivePosition;
}

/** One decision a rule gave for one consumed agenda entry. */
export interface VillageRecordedDecision {
  readonly entry: ScheduleEntry;
  readonly decision: VillageDecision;
}

/** A replayable operator or time command of the campaign log. */
export type VillageLogCommand =
  | { readonly kind: "ADVANCE"; readonly target: Instant }
  | { readonly kind: "PAUSE"; readonly paused: boolean };

/**
 * One replay record: the command, the rule decisions it consumed, the closed
 * outcome, the causal history produced and the canonical hash after it.
 */
export interface VillageLogRecord {
  readonly command: VillageLogCommand;
  readonly decisions: readonly VillageRecordedDecision[];
  readonly outcome: VillageAdvanceOutcome | null;
  readonly history: readonly VillageAdvanceRecord[];
  readonly nextWake: VillageAdvanceWake | null;
  readonly stateHash: string;
}

/** One immutable page of the replay log, chained by canonical digest. */
export interface VillageLogSegment {
  readonly formatVersion: number;
  readonly sequence: number;
  readonly first: number;
  readonly last: number;
  readonly previous: string;
  readonly records: readonly VillageLogRecord[];
  readonly digest: string;
}

/** Segment body that the canonical digest covers. */
export type VillageLogSegmentBody = Omit<VillageLogSegment, "digest">;

/** Input of a new page; the segment digest is computed by the codec. */
export interface VillageSegmentInput {
  readonly sequence: number;
  readonly first: number;
  readonly previous: string;
  readonly records: readonly VillageLogRecord[];
}

/** Header of one segment inside a confirmed manifest. */
export interface VillageManifestSegment {
  readonly sequence: number;
  readonly first: number;
  readonly last: number;
  readonly previous: string;
  readonly digest: string;
}

/** Reference to a checkpoint confirmed by the manifest. */
export interface VillageCheckpointRef {
  readonly position: VillageLogPosition;
  readonly signature: string;
}

/** Confirmed manifest of one campaign log and its snapshots. */
export interface VillageManifest {
  readonly formatVersion: number;
  readonly campaign: VillageCampaignId;
  readonly versions: VillageFormatVersions;
  readonly checkpoints: readonly VillageCheckpointRef[];
  readonly segments: readonly VillageManifestSegment[];
  /** Chain root: the last segment digest, or the origin root when empty. */
  readonly root: string;
  /** Canonical signature over the manifest without this field. */
  readonly confirmation: string;
}

/** Manifest body that the confirmed signature covers. */
export type VillageManifestBody = Omit<VillageManifest, "confirmation">;

/** Values that confirm a manifest from sealed segments and checkpoints. */
export interface VillageManifestInput {
  readonly campaign: VillageCampaignId;
  readonly segments: readonly VillageLogSegment[];
  readonly checkpoints: readonly VillageCheckpoint[];
}

/** Expected failures of checkpoint, log and manifest operations. */
export const VILLAGE_CHECKPOINT_ERROR_CODES = [
  "INVALID_CHECKPOINT",
  "INCOMPLETE_CHECKPOINT",
  "UNSUPPORTED_CHECKPOINT_VERSION",
  "CHECKPOINT_UNCONFIRMED",
  "INVALID_LOG_SEGMENT",
  "UNSUPPORTED_LOG_VERSION",
  "SEGMENT_MISSING",
  "SEGMENT_TRUNCATED",
  "SEGMENT_MISMATCH",
  "INVALID_MANIFEST",
  "UNSUPPORTED_MANIFEST_VERSION",
  "MANIFEST_UNCONFIRMED",
  "VERSION_MISMATCH",
  "INVALID_TARGET",
  "RECORDING_FAILED",
  "REPLAY_DIVERGENCE",
] as const;

/** Error code of an expected checkpoint failure. */
export type VillageCheckpointErrorCode = (typeof VILLAGE_CHECKPOINT_ERROR_CODES)[number];

/** Last verified prefix of a log: segments, records and chain root. */
export interface VillageIntactPrefix {
  readonly segments: number;
  readonly records: number;
  readonly root: string;
}

/** Expected failure with the smallest reproducible diagnosis. */
export interface VillageCheckpointError {
  readonly code: VillageCheckpointErrorCode;
  readonly field?: string;
  readonly segment?: number;
  readonly position?: number;
  readonly instant?: Instant;
  readonly version?: number;
  readonly expected?: string;
  readonly actual?: string;
  readonly lastIntact?: VillageIntactPrefix;
  readonly advance?: VillageAdvanceError;
}

/** What inspecting a log found: the confirmed flag, intact prefix and failure. */
export interface VillageLogInspection {
  readonly confirmed: boolean;
  readonly intact: VillageIntactPrefix;
  readonly failure: VillageCheckpointError | null;
}

/** State and record produced by recording one command. */
export interface VillageCommandCapture {
  readonly state: VillageAdvanceState;
  readonly record: VillageLogRecord;
}

/** Full reading of the confirmed log from its origin to a target position. */
export interface VillageReplayRequest {
  readonly initialState: VillageAdvanceState;
  readonly manifest: VillageManifest;
  readonly segments: readonly VillageLogSegment[];
  readonly target?: number;
}

/** Result of replaying the log from a starting state. */
export interface VillageReplayResult {
  readonly state: VillageAdvanceState;
  readonly position: VillageLogPosition;
  readonly hash: string;
  readonly nextWake: VillageAdvanceWake | null;
  readonly history: readonly VillageAdvanceRecord[];
  readonly replayedRecords: number;
}

/** Request of a checkpoint restore; only the later stretch is read. */
export interface VillageRestoreRequest {
  readonly manifest: VillageManifest;
  readonly checkpoint: VillageCheckpoint;
  readonly segments: readonly VillageLogSegment[];
  readonly target?: number;
}

/** Result of restoring a confirmed checkpoint and its later stretch. */
export interface VillageRestoreResult extends VillageReplayResult {
  readonly campaign: VillageCampaignId;
  readonly archive: VillageArchivePosition;
}
