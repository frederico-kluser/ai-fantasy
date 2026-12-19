/**
 * Tick loop and event interleaving of an embedded encounter (ADR 0046,
 * LAR-03). A tick of five seconds opens its legacy drawer; external events in
 * the tick window are applied at their own instant before it. An urgency
 * cancels the current and later ticks and carries the elapsed seconds of the
 * canceled tick to the body remainder. Every tick and every event is applied
 * exactly once by the single authority that advances the occupation.
 */
import { TICK_SECONDS } from "../domain/constants.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { DrawRecord } from "../rng/drawer.ts";
import type { EngineEvent } from "../scene/events.ts";
import { finishStep } from "../scene/step.ts";
import type { SceneState } from "../scene/state.ts";
import { advanceTick, type TickPlan } from "../scene/ticks.ts";
import type { VillageArchive } from "./archive-types.ts";
import type { Instant } from "./calendar.ts";
import { recordEncounterExit, recordEncounterExternal } from "./encounter-archive.ts";
import type { EncounterInterruptionRecord } from "./encounter-archive.ts";
import { encounterResidentOf } from "./encounter-projection.ts";
import { plusInstant } from "./encounter-support.ts";
import type {
  EncounterError,
  EncounterExitFact,
  EncounterExternalEvent,
  EncounterExternalFact,
  EncounterProjection,
  EncounterState,
  EncounterTemporalFact,
} from "./encounter-types.ts";

/** The mutable progress of one advancement, kept as immutable values. */
export interface Running {
  readonly scene: SceneState;
  readonly archive: VillageArchive;
  readonly facts: readonly EncounterTemporalFact[];
  readonly applied: readonly EncounterExternalEvent[];
  readonly instant: Instant;
  readonly bodySeconds: number;
  readonly executedTicks: number;
  readonly events: readonly EngineEvent[];
  readonly draws: readonly DrawRecord[];
}

/** The accounting of one interrupting urgency. */
export interface Interruption {
  readonly event: EncounterExternalEvent;
  readonly executedTicks: number;
  readonly cancelledTicks: number;
  readonly bodySeconds: number;
}

interface EventPass {
  readonly running: Running;
  readonly next: number;
  readonly interruption: Interruption | null;
}

function applyExternal(
  running: Running,
  projection: EncounterProjection,
  event: EncounterExternalEvent,
  interruption?: EncounterInterruptionRecord,
): Result<Running, EncounterError> {
  const recorded = recordEncounterExternal(running.archive, projection, event, interruption);
  if (!recorded.ok) return recorded;
  const fact: EncounterExternalFact = {
    kind: "EXTERNAL",
    at: event.instant,
    event,
    archiveFact: recorded.value.fact,
  };
  return ok({
    ...running,
    archive: recorded.value.archive,
    facts: [...running.facts, fact],
    applied: [...running.applied, event],
  });
}

interface ExitBatch {
  readonly archive: VillageArchive;
  readonly facts: readonly EncounterTemporalFact[];
}

function recordExits(
  running: Running,
  projection: EncounterProjection,
  events: readonly EngineEvent[],
  tickStart: Instant,
  tickEnd: Instant,
): Result<ExitBatch, EncounterError> {
  let archive = running.archive;
  let facts = running.facts;
  for (const event of events) {
    if (event.kind !== "CharacterLeft") continue;
    const recorded = recordEncounterExit(archive, projection, {
      at: tickStart,
      until: tickEnd,
      character: event.character,
      tick: event.tick,
    });
    if (!recorded.ok) return recorded;
    archive = recorded.value.archive;
    const resident = encounterResidentOf(projection, event.character);
    if (resident === null) return err({ code: "INVALID_CAST", character: event.character });
    const fact: EncounterExitFact = {
      kind: "EXIT",
      at: tickStart,
      tick: event.tick,
      character: event.character,
      resident,
      archiveFact: recorded.value.fact,
    };
    facts = [...facts, fact];
  }
  return ok({ archive, facts });
}

function applyTick(
  running: Running,
  projection: EncounterProjection,
  plan: TickPlan,
  tickStart: Instant,
  tickEnd: Instant,
): Result<Running, EncounterError> {
  const advanced = advanceTick(running.scene, running.scene.tick, plan);
  const exits = recordExits(running, projection, advanced.events, tickStart, tickEnd);
  if (!exits.ok) return exits;
  return ok({
    ...running,
    scene: advanced.state,
    archive: exits.value.archive,
    facts: exits.value.facts,
    instant: tickEnd,
    executedTicks: running.executedTicks + 1,
    events: [...running.events, ...advanced.events],
    draws: [...running.draws, ...advanced.draws],
  });
}

function interruptionRecord(
  event: EncounterExternalEvent,
  executedTicks: number,
  cancelledTicks: number,
  bodySeconds: number,
): Interruption {
  return { event, executedTicks, cancelledTicks, bodySeconds };
}

function applyUrgency(
  running: Running,
  projection: EncounterProjection,
  event: EncounterExternalEvent,
  tickStart: Instant,
  totalTicks: number,
): Result<{ readonly running: Running; readonly interruption: Interruption }, EncounterError> {
  const bodySeconds = running.bodySeconds + (event.instant - tickStart);
  const interruption = interruptionRecord(
    event,
    running.executedTicks,
    totalTicks - running.executedTicks,
    bodySeconds,
  );
  const recorded = applyExternal(running, projection, event, interruption);
  if (!recorded.ok) return recorded;
  return ok({
    running: { ...recorded.value, bodySeconds, instant: event.instant },
    interruption,
  });
}

function sameInstantAfter(
  running: Running,
  projection: EncounterProjection,
  events: readonly EncounterExternalEvent[],
  index: number,
  at: Instant,
): Result<{ readonly running: Running; readonly next: number }, EncounterError> {
  let current = running;
  let cursor = index;
  while (cursor < events.length && events[cursor]?.instant === at) {
    const event = events[cursor];
    if (event !== undefined) {
      const recorded = applyExternal(current, projection, event);
      if (!recorded.ok) return recorded;
      current = recorded.value;
    }
    cursor += 1;
  }
  return ok({ running: current, next: cursor });
}

interface TickWindow {
  readonly running: Running;
  readonly projection: EncounterProjection;
  readonly events: readonly EncounterExternalEvent[];
  readonly index: number;
  readonly tickStart: Instant;
  readonly tickEnd: Instant;
  readonly totalTicks: number;
}

function passUrgency(
  window: TickWindow,
  event: EncounterExternalEvent,
): Result<EventPass, EncounterError> {
  const urgent = applyUrgency(
    window.running,
    window.projection,
    event,
    window.tickStart,
    window.totalTicks,
  );
  if (!urgent.ok) return urgent;
  const same = sameInstantAfter(
    urgent.value.running,
    window.projection,
    window.events,
    window.index + 1,
    event.instant,
  );
  if (!same.ok) return same;
  return ok({
    running: same.value.running,
    next: same.value.next,
    interruption: urgent.value.interruption,
  });
}

function passTickEvents(window: TickWindow): Result<EventPass, EncounterError> {
  let current = window.running;
  let cursor = window.index;
  while (cursor < window.events.length) {
    const event = window.events[cursor];
    if (event === undefined || event.instant >= window.tickEnd) break;
    if (event.kind === "URGENCY") {
      return passUrgency({ ...window, running: current, index: cursor }, event);
    }
    const recorded = applyExternal(current, window.projection, event);
    if (!recorded.ok) return recorded;
    current = recorded.value;
    cursor += 1;
  }
  return ok({ running: current, next: cursor, interruption: null });
}

/** The input of `runTicks`: the pending occupation and the fresh external events. */
export interface TickLoop {
  readonly running: Running;
  readonly projection: EncounterProjection;
  readonly plan: TickPlan;
  readonly totalTicks: number;
  readonly events: readonly EncounterExternalEvent[];
}

/** The result of `runTicks`: the progress, the next unprocessed event and any interruption. */
export interface TickRun {
  readonly running: Running;
  readonly next: number;
  readonly interruption: Interruption | null;
}

/**
 * Runs the pending ticks of the decided command until it completes or an
 * urgency interrupts it. Events are applied at their instant before the tick
 * that would occupy it; events after the occupation stay unprocessed.
 */
export function runTicks(loop: TickLoop): Result<TickRun, EncounterError> {
  let current = loop.running;
  let cursor = 0;
  while (current.executedTicks < loop.totalTicks) {
    const tickStart = current.instant;
    const tickEnd = plusInstant(tickStart, TICK_SECONDS);
    const pass = passTickEvents({
      running: current,
      projection: loop.projection,
      events: loop.events,
      index: cursor,
      tickStart,
      tickEnd,
      totalTicks: loop.totalTicks,
    });
    if (!pass.ok) return pass;
    current = pass.value.running;
    cursor = pass.value.next;
    if (pass.value.interruption !== null) {
      return ok({ running: current, next: cursor, interruption: pass.value.interruption });
    }
    const ticked = applyTick(current, loop.projection, loop.plan, tickStart, tickEnd);
    if (!ticked.ok) return ticked;
    current = ticked.value;
  }
  return ok({ running: current, next: cursor, interruption: null });
}

/** The input of `finalize`: the encounter and the progress after the ticks. */
export interface Finalizer {
  readonly encounter: EncounterState;
  readonly running: Running;
  readonly totalTicks: number;
  readonly interrupted: boolean;
  readonly events: readonly EncounterExternalEvent[];
  readonly next: number;
}

/** The finished continuation, its legacy events and the events left pending. */
export interface Finalized {
  readonly encounter: EncounterState;
  readonly events: readonly EngineEvent[];
  readonly draws: readonly DrawRecord[];
  readonly remaining: readonly EncounterExternalEvent[];
  readonly ended: boolean;
}

/** Closes the occupation: the pending ticks, the next instant and the slice end. */
export function finalize(input: Finalizer): Finalized {
  const finished = finishStep(input.running.scene, input.running.events, input.running.draws);
  const pendingTicks = input.interrupted ? 0 : input.totalTicks - input.running.executedTicks;
  const nextInstant = plusInstant(input.running.instant, pendingTicks * TICK_SECONDS);
  const decided =
    input.encounter.decided === null
      ? null
      : { ...input.encounter.decided, executedTicks: input.running.executedTicks };
  return {
    encounter: {
      ...input.encounter,
      scene: finished.state,
      archive: input.running.archive,
      instant: input.running.instant,
      nextInstant,
      decided,
      pending: { ticks: pendingTicks, bodySeconds: input.running.bodySeconds },
      facts: input.running.facts,
      applied: input.running.applied,
    },
    events: finished.events,
    draws: finished.draws,
    remaining: input.events.slice(input.next),
    ended: finished.ended,
  };
}
