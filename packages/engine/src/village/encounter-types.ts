/**
 * Public values of the embedded local encounter contract (village.md §3.4,
 * ADR 0046, LAR-03). An encounter projects village participants onto the small
 * cast of a conversation scene and embeds that scene in village seconds: the
 * decided act, its hearers at emission, the pending tick intervals and the
 * next instant are one serializable continuation. Members of the village who
 * are not in the meeting attention are never listeners; the cast limit is an
 * explicit group policy that keeps the extra residents in their agenda.
 */
import type { ActLabel } from "../acts/label.ts";
import type { ActPerspective } from "../acts/perspectives.ts";
import type { CharacterId, FactId } from "../domain/ids.ts";
import type { AwaitedInput } from "../scene/step.ts";
import type { EngineEvent } from "../scene/events.ts";
import type { SceneState } from "../scene/state.ts";
import type { TickPace } from "../character/tick.ts";
import type { DrawRecord } from "../rng/drawer.ts";
import type { ArchiveError, VillageArchive } from "./archive-types.ts";
import type { Instant } from "./calendar.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { ResidentId, VillageFactId, VillagePlaceId } from "./ids.ts";
import type { VillageVisits, VisitsError } from "./visits-types.ts";

/** Version of the encounter continuation document. */
export const ENCOUNTER_FORMAT_VERSION = 1;

/** Version of the participant projection contract. */
export const ENCOUNTER_PROJECTION_VERSION = 1;

/** Closed vocabulary of external events interleaved into a local encounter. */
export const ENCOUNTER_EXTERNAL_KINDS = ["ARRIVAL", "URGENCY", "CHARGE"] as const;

/** Kind of an external event. */
export type EncounterExternalKind = (typeof ENCOUNTER_EXTERNAL_KINDS)[number];

/** A resident enters the place of the encounter; already emitted acts are not replayed to it. */
export interface EncounterArrival {
  readonly kind: "ARRIVAL";
  readonly eventId: VillageFactId;
  readonly instant: Instant;
  readonly resident: ResidentId;
}

/** An external urgency interrupts the occupation and cancels its unexecuted ticks. */
export interface EncounterUrgency {
  readonly kind: "URGENCY";
  readonly eventId: VillageFactId;
  readonly instant: Instant;
}

/** A domestic charge (external deadline) applied once at its instant, outside the local scene. */
export interface EncounterCharge {
  readonly kind: "CHARGE";
  readonly eventId: VillageFactId;
  readonly instant: Instant;
  readonly resident: ResidentId;
  readonly amount: number;
}

/** A typed external event of an encounter, with its stable id and instant. */
export type EncounterExternalEvent = EncounterArrival | EncounterUrgency | EncounterCharge;

/** How the cast of an encounter is chosen and who may hear an act. */
export interface EncounterProjectionPolicy {
  readonly castLimit: number;
  readonly castOrder: "RESIDENT_ID";
  readonly attention: "MEETING_ATTENTION";
  readonly overflow: "KEPT_IN_AGENDA";
  readonly observers: "VISIBLE_NOT_LISTENERS";
  readonly listeners: "AT_EMISSION";
}

/** Visible groups of one local meeting. No resident in these groups is discarded. */
export interface EncounterGroups {
  /** The meeting attention, sorted by resident id and never truncated. */
  readonly attention: readonly ResidentId[];
  /** Residents present at the place at the projection instant, sorted. */
  readonly present: readonly ResidentId[];
  /** Scene cast: the first `castLimit` attention residents in ascending id order. */
  readonly cast: readonly ResidentId[];
  /** Attention residents beyond the cast limit; they keep their agenda and attention. */
  readonly castOverflow: readonly ResidentId[];
  /** Present residents outside the attention: visible, never listeners. */
  readonly observers: readonly ResidentId[];
  /** Residents authorized to enter the place, sorted. */
  readonly allowed: readonly ResidentId[];
}

/** The participant projection of one meeting at one instant. */
export interface EncounterProjection {
  readonly formatVersion: typeof ENCOUNTER_PROJECTION_VERSION;
  readonly meetingId: VillageFactId;
  readonly place: VillagePlaceId;
  readonly at: Instant;
  readonly groups: EncounterGroups;
  readonly policy: EncounterProjectionPolicy;
}

/** The policy object carried by every projection. */
export const ENCOUNTER_PROJECTION_POLICY_INPUT = {
  castOrder: "RESIDENT_ID",
  attention: "MEETING_ATTENTION",
  overflow: "KEPT_IN_AGENDA",
  observers: "VISIBLE_NOT_LISTENERS",
  listeners: "AT_EMISSION",
} as const;

/** A hearer of an act at its emission: the resident and the judged perspective. */
export interface EncounterListener {
  readonly character: CharacterId;
  readonly resident: ResidentId;
  readonly perspective: ActPerspective;
}

/** One act converted to a temporal fact, with its hearers frozen at emission. */
export interface EncounterActFact {
  readonly kind: "ACT";
  readonly at: Instant;
  readonly tick: number;
  readonly fact: FactId;
  readonly archiveFact: VillageFactId;
  readonly author: CharacterId;
  readonly resident: ResidentId;
  readonly label: ActLabel;
  /** Planned cost of the act in ticks, at emission. */
  readonly ticks: number;
  readonly listeners: readonly EncounterListener[];
}

/** One tick of silence converted to a temporal fact. */
export interface EncounterSilenceFact {
  readonly kind: "SILENCE";
  readonly at: Instant;
  readonly tick: number;
  readonly silentTicks: number;
  readonly archiveFact: VillageFactId;
}

/** One departure from the scene converted to a temporal fact. */
export interface EncounterExitFact {
  readonly kind: "EXIT";
  readonly at: Instant;
  readonly tick: number;
  readonly character: CharacterId;
  readonly resident: ResidentId;
  readonly archiveFact: VillageFactId;
}

/** One interleaved external event converted to a temporal fact. */
export interface EncounterExternalFact {
  readonly kind: "EXTERNAL";
  readonly at: Instant;
  readonly event: EncounterExternalEvent;
  readonly archiveFact: VillageFactId;
}

/** A temporal fact of an encounter: act, silence, exit or external event. */
export type EncounterTemporalFact =
  EncounterActFact | EncounterSilenceFact | EncounterExitFact | EncounterExternalFact;

/** The decided command whose ticks are pending (or were canceled by an interruption). */
export interface EncounterDecided {
  readonly kind: "ACT" | "SILENCE";
  /** Absolute instant at which the command was decided and its semantics emitted. */
  readonly at: Instant;
  /** Legacy slice tick of the decision point. */
  readonly tick: number;
  /** Planned cost in ticks. */
  readonly ticks: number;
  /** Ticks already executed. */
  readonly executedTicks: number;
  readonly fact: FactId | null;
  readonly archiveFact: VillageFactId;
  readonly author: CharacterId | null;
  readonly resident: ResidentId | null;
  readonly label: ActLabel | null;
  readonly listeners: readonly EncounterListener[];
  readonly pace: TickPace;
  readonly lying: readonly CharacterId[];
}

/** Pending tick intervals of the decided command and the elapsed body remainder in seconds. */
export interface EncounterPending {
  readonly ticks: number;
  readonly bodySeconds: number;
}

/** The serializable continuation of an active local scene in village seconds. */
export interface EncounterState {
  readonly formatVersion: typeof ENCOUNTER_FORMAT_VERSION;
  readonly projection: EncounterProjection;
  readonly scene: SceneState;
  readonly archive: VillageArchive;
  /** Absolute instant of the last closed boundary (decision, tick or interruption). */
  readonly instant: Instant;
  /** Absolute instant of the next decision point after the pending ticks. */
  readonly nextInstant: Instant;
  readonly decided: EncounterDecided | null;
  readonly pending: EncounterPending;
  /** Temporal facts in occurrence order. */
  readonly facts: readonly EncounterTemporalFact[];
  /** External events already applied, sorted by instant and event id. */
  readonly applied: readonly EncounterExternalEvent[];
}

/** Input of `openEncounter`: the village projection and the local scene of its cast. */
export interface OpenEncounterInput {
  readonly foundation: VillageFoundation;
  readonly visits: VillageVisits;
  readonly meetingId: VillageFactId;
  readonly at: Instant;
  readonly scene: SceneState;
  readonly archive?: VillageArchive;
}

/** Request of `projectEncounterParticipants`. */
export interface EncounterProjectionRequest {
  readonly meetingId: VillageFactId;
  readonly at: Instant;
}

/** Expected failures of the encounter operations, as values. */
export const ENCOUNTER_ERROR_CODES = [
  "UNSUPPORTED_ENCOUNTER_VERSION",
  "INVALID_ENCOUNTER",
  "INVALID_PROJECTION",
  "VISITS_ERROR",
  "UNKNOWN_MEETING",
  "OUTSIDE_MEETING",
  "INVALID_CAST",
  "INVALID_EVENT",
  "INVALID_INPUT",
  "PAST_EVENT",
  "EVENT_CONFLICT",
  "ALREADY_DECIDED",
  "STEP_ERROR",
  "ARCHIVE_ERROR",
] as const;

/** Error code of an expected encounter failure. */
export type EncounterErrorCode = (typeof ENCOUNTER_ERROR_CODES)[number];

/** One expected encounter failure with the smallest reproducible diagnosis. */
export interface EncounterError {
  readonly code: EncounterErrorCode;
  readonly field?: string;
  readonly meetingId?: number;
  readonly instant?: number;
  readonly eventId?: number;
  readonly resident?: number;
  readonly character?: number;
  readonly visits?: VisitsError;
  readonly archive?: ArchiveError;
  readonly step?: { readonly code: string };
}

/** Outcome of one `advanceEncounter` call. */
export type EncounterAdvanceOutcome =
  | { readonly kind: "COMPLETED"; readonly ended: boolean }
  | {
      readonly kind: "INTERRUPTED";
      readonly eventId: VillageFactId;
      readonly at: Instant;
      readonly executedTicks: number;
      readonly cancelledTicks: number;
      readonly bodySeconds: number;
      readonly ended: boolean;
    }
  | { readonly kind: "WAITING"; readonly player: CharacterId }
  | { readonly kind: "IDLE" }
  | { readonly kind: "ENDED" };

/** The continuation after `decideEncounter`, with its legacy events and draws. */
export interface EncounterDecisionResult {
  readonly encounter: EncounterState;
  readonly events: readonly EngineEvent[];
  readonly draws: readonly DrawRecord[];
}

/** The continuation after `advanceEncounter`, the legacy events and the events left pending. */
export interface EncounterAdvanceResult {
  readonly encounter: EncounterState;
  readonly events: readonly EngineEvent[];
  readonly draws: readonly DrawRecord[];
  readonly outcome: EncounterAdvanceOutcome;
  readonly remaining: readonly EncounterExternalEvent[];
}

/** Request of `advanceEncounter`: external events to interleave in the pending occupation. */
export interface EncounterAdvanceRequest {
  readonly events?: readonly EncounterExternalEvent[];
}

/** The player awaited by `state`, or `null` when the scene is not waiting. */
export function awaitingOfEncounter(state: EncounterState): AwaitedInput | null {
  return state.scene.awaiting === null
    ? null
    : { kind: "PLAYER_ACT", characterId: state.scene.awaiting.player };
}
