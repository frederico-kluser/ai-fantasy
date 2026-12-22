/**
 * Public advancement of an embedded encounter (ADR 0046, LAR-03): the caller
 * passes the external events of the pending occupation, the adapter runs the
 * remaining ticks, interleaves those events and closes the occupation with its
 * outcome. The tick loop and its accounting live in `encounter-run.ts`.
 */
import { err, ok, type Result } from "../domain/result.ts";
import { parseEncounterExternalEvents } from "./encounter-schema.ts";
import {
  finalize,
  runTicks,
  type Finalized,
  type Interruption,
  type Running,
} from "./encounter-run.ts";
import { freshEvents, versionError } from "./encounter-support.ts";
import type {
  EncounterAdvanceOutcome,
  EncounterAdvanceRequest,
  EncounterAdvanceResult,
  EncounterDecided,
  EncounterError,
  EncounterExternalEvent,
  EncounterState,
} from "./encounter-types.ts";

function runningOf(encounter: EncounterState, decided: EncounterDecided): Running {
  return {
    scene: encounter.scene,
    archive: encounter.archive,
    facts: encounter.facts,
    applied: encounter.applied,
    instant: encounter.instant,
    bodySeconds: encounter.pending.bodySeconds,
    executedTicks: decided.executedTicks,
    events: [],
    draws: [],
  };
}

function outcomeOf(
  interruption: Interruption | null,
  finalized: Finalized,
): EncounterAdvanceOutcome {
  if (interruption === null) return { kind: "COMPLETED", ended: finalized.ended };
  return {
    kind: "INTERRUPTED",
    eventId: interruption.event.eventId,
    at: interruption.event.instant,
    executedTicks: interruption.executedTicks,
    cancelledTicks: interruption.cancelledTicks,
    bodySeconds: interruption.bodySeconds,
    ended: finalized.ended,
  };
}

function advanceTicksOnly(
  encounter: EncounterState,
  events: readonly EncounterExternalEvent[],
): Result<EncounterAdvanceResult, EncounterError> {
  const decided = encounter.decided;
  if (decided === null) return err({ code: "INVALID_ENCOUNTER", field: "decided" });
  const run = runTicks({
    running: runningOf(encounter, decided),
    projection: encounter.projection,
    plan: { ticks: encounter.pending.ticks, pace: decided.pace, lying: decided.lying },
    totalTicks: decided.ticks,
    events,
  });
  if (!run.ok) return run;
  const interruption = run.value.interruption;
  const finalized = finalize({
    encounter,
    running: run.value.running,
    totalTicks: decided.ticks,
    interrupted: interruption !== null,
    events,
    next: run.value.next,
  });
  return ok({
    encounter: finalized.encounter,
    events: finalized.events,
    draws: finalized.draws,
    remaining: finalized.remaining,
    outcome: outcomeOf(interruption, finalized),
  });
}

function idleAdvance(
  encounter: EncounterState,
  events: readonly EncounterExternalEvent[],
): EncounterAdvanceResult {
  if (encounter.scene.ended !== null) {
    return { encounter, events: [], draws: [], outcome: { kind: "ENDED" }, remaining: events };
  }
  if (encounter.scene.awaiting !== null) {
    return {
      encounter,
      events: [],
      draws: [],
      outcome: { kind: "WAITING", player: encounter.scene.awaiting.player },
      remaining: events,
    };
  }
  return { encounter, events: [], draws: [], outcome: { kind: "IDLE" }, remaining: events };
}

/**
 * Advances the pending ticks of the decided act (or silence), interleaving the
 * external events whose instants fall in their occupation. An urgency cancels
 * the current and later ticks, adds the elapsed seconds of the canceled tick
 * to the body remainder and records the interruption; events at the same
 * instant are still applied once. Events after the occupation stay in
 * `remaining`. Without events the scene state, events, draws and hash match
 * one legacy `step` once `decideEncounter` and this call are concatenated.
 */
export function advanceEncounter(
  encounter: EncounterState,
  request: EncounterAdvanceRequest = {},
): Result<EncounterAdvanceResult, EncounterError> {
  const unsupported = versionError(encounter);
  if (unsupported !== null) return err(unsupported);
  const parsed = parseEncounterExternalEvents(request.events ?? []);
  if (!parsed.ok) return err(parsed.error);
  const fresh = freshEvents(encounter, parsed.value);
  if (!fresh.ok) return fresh;
  if (encounter.scene.ended !== null || encounter.pending.ticks === 0) {
    return ok(idleAdvance(encounter, fresh.value));
  }
  if (encounter.decided === null) return err({ code: "INVALID_ENCOUNTER", field: "decided" });
  return advanceTicksOnly(encounter, fresh.value);
}
