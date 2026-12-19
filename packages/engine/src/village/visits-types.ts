/**
 * Public values of the village visits, presence and local encounters contract
 * (village.md §3.4, ADR 0042, LAR-02). An agenda stay is a planned occupation
 * of one resident at a place; a move is a logical event with a configurable
 * unavailability interval; a meeting is an attention overlay on residents who
 * are already present at a common place and time. Entry permission, presence
 * and attention stay separate. The state stores only integers, stable ids and
 * closed vocabulary names, never prose.
 */
import type { ArchiveError, ArchiveFact, ArchiveNews, VillageArchive } from "./archive-types.ts";
import type { Instant } from "./calendar.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";

/** Version of the canonical visits state. */
export const VISITS_FORMAT_VERSION = 1;

/** Closed vocabulary of planned stay activities. */
export const VISIT_ACTIVITIES = ["WORK", "VISIT", "REST", "LEISURE"] as const;

/** Activity of one planned stay. */
export type VisitActivity = (typeof VISIT_ACTIVITIES)[number];

/** Expected failures of the visits operations, as values. */
export const VISITS_ERROR_CODES = [
  "UNSUPPORTED_VISITS_VERSION",
  "INVALID_VISITS",
  "INVALID_FOUNDATION",
  "INVALID_ARCHIVE",
  "UNKNOWN_RESIDENT",
  "UNKNOWN_PLACE",
  "UNKNOWN_MEETING",
  "INVALID_EVENT_ID",
  "EVENT_EXISTS",
  "INVALID_INTERVAL",
  "INVALID_ACTIVITY",
  "INVALID_STAY",
  "INVALID_MOVE",
  "INVALID_MEETING",
  "ENTRY_DENIED",
  "AGENDA_CONFLICT",
  "CAPACITY_EXCEEDED",
  "NO_COMMON_PLACE",
  "NOT_PRESENT",
  "NOT_AT_ORIGIN",
  "NO_DESTINATION_STAY",
  "MEETING_CONFLICT",
  "ARCHIVE_ERROR",
] as const;

/** Error code of an expected visits failure. */
export type VisitsErrorCode = (typeof VISITS_ERROR_CODES)[number];

/** One planned stay of a resident at a place, over `[from, until)`. */
export interface AgendaStay {
  readonly eventId: VillageFactId;
  readonly resident: ResidentId;
  readonly place: VillagePlaceId;
  readonly activity: VisitActivity;
  readonly from: Instant;
  readonly until: Instant;
}

/**
 * One logical move of a resident between two places. During
 * `[departAt, arriveAt)` the resident is unavailable and present nowhere;
 * `arriveAt = departAt + unavailableSeconds`.
 */
export interface MoveEvent {
  readonly eventId: VillageFactId;
  readonly resident: ResidentId;
  readonly fromPlace: VillagePlaceId;
  readonly toPlace: VillagePlaceId;
  readonly departAt: Instant;
  readonly unavailableSeconds: number;
  readonly arriveAt: Instant;
}

/** One meeting: the attention set over residents present at the place and time. */
export interface MeetingEvent {
  readonly eventId: VillageFactId;
  readonly place: VillagePlaceId;
  readonly from: Instant;
  readonly until: Instant;
  /** Residents paying attention, sorted and without repetition. */
  readonly attention: readonly ResidentId[];
}

/** Canonical visits state: stays, moves and meetings in canonical order. */
export interface VillageVisits {
  readonly formatVersion: typeof VISITS_FORMAT_VERSION;
  readonly stays: readonly AgendaStay[];
  readonly moves: readonly MoveEvent[];
  readonly meetings: readonly MeetingEvent[];
}

/** Request for one planned stay. */
export interface AgendaStayRequest {
  readonly eventId: VillageFactId;
  readonly resident: ResidentId;
  readonly place: VillagePlaceId;
  readonly activity: VisitActivity;
  readonly from: Instant;
  readonly until: Instant;
}

/** Request for one logical move. */
export interface MoveRequest {
  readonly eventId: VillageFactId;
  readonly resident: ResidentId;
  readonly fromPlace: VillagePlaceId;
  readonly toPlace: VillagePlaceId;
  readonly departAt: Instant;
  readonly unavailableSeconds: number;
}

/** Request for one meeting over an explicit attention set. */
export interface MeetingRequest {
  readonly eventId: VillageFactId;
  readonly place: VillagePlaceId;
  readonly from: Instant;
  readonly until: Instant;
  readonly attention: readonly ResidentId[];
}

/** Time window used to clip common meeting options. */
export interface MeetingWindow {
  readonly from: Instant;
  readonly until: Instant;
}

/** One common place and time interval where every resident can meet. */
export interface MeetingOption {
  readonly place: VillagePlaceId;
  readonly from: Instant;
  readonly until: Instant;
}

/** One presence interval of a resident at a place, over `[from, until)`. */
export interface PresenceInterval {
  readonly resident: ResidentId;
  readonly place: VillagePlaceId;
  readonly from: Instant;
  readonly until: Instant;
}

/** Expected visit failure with the smallest reproducible diagnosis. */
export interface VisitsError {
  readonly code: VisitsErrorCode;
  readonly field?: string;
  readonly eventId?: number;
  readonly conflictingEvent?: number;
  readonly resident?: number;
  readonly place?: number;
  readonly from?: number;
  readonly until?: number;
  readonly departAt?: number;
  readonly arriveAt?: number;
  readonly capacity?: number;
  readonly count?: number;
  readonly archiveError?: ArchiveError;
}

/** Archive occurrence and private copies produced by one meeting. */
export interface MeetingMemories {
  readonly archive: VillageArchive;
  readonly fact: ArchiveFact;
  readonly news: readonly ArchiveNews[];
}
