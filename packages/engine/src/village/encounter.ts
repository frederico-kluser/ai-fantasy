/**
 * Opening and deciding an embedded local encounter (village.md §3.4, ADR 0046,
 * LAR-03). The decision point is split from its ticks: `decideEncounter` emits
 * the act (or the silence) with its hearers at emission and leaves its ticks
 * pending; the continuation is serializable between decision and ticks. Ticks
 * and external events live in `encounter-advance.ts`.
 */
import { actEntry } from "../acts/rules.ts";
import { TICK_SECONDS } from "../domain/constants.ts";
import { compareIds } from "../domain/ids.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { ActResolved, EngineEvent, Silence } from "../scene/events.ts";
import { engineInputSchema, type EngineInput } from "../scene/input.ts";
import { beginStep } from "../scene/step.ts";
import type { SceneState } from "../scene/state.ts";
import type { TickPlan } from "../scene/ticks.ts";
import { rulesOf } from "../scene/view.ts";
import { checkVillageArchive, emptyVillageArchive } from "./archive.ts";
import type { Instant } from "./calendar.ts";
import { recordEncounterAct, recordEncounterSilence } from "./encounter-archive.ts";
import { encounterResidentOf, projectEncounterParticipants } from "./encounter-projection.ts";
import { plusInstant, versionError } from "./encounter-support.ts";
import {
  ENCOUNTER_FORMAT_VERSION,
  type EncounterActFact,
  type EncounterDecided,
  type EncounterDecisionResult,
  type EncounterError,
  type EncounterListener,
  type EncounterProjection,
  type EncounterSilenceFact,
  type EncounterState,
  type OpenEncounterInput,
} from "./encounter-types.ts";
import type { VillageFactId } from "./ids.ts";

function validateScene(projection: EncounterProjection, scene: SceneState): EncounterError | null {
  if (scene.ended !== null || scene.awaiting !== null || scene.tick !== 0) {
    return { code: "INVALID_ENCOUNTER", field: "scene" };
  }
  if (scene.characters.length !== projection.groups.cast.length) {
    return { code: "INVALID_CAST", field: "cast" };
  }
  const ids = scene.characters.map((character) => character.id);
  const sorted = [...ids].sort((first, second) => compareIds(first, second));
  if (ids.some((id, index) => id !== index || sorted[index] !== id)) {
    return { code: "INVALID_CAST", field: "cast" };
  }
  return null;
}

/**
 * Opens an encounter from the projection of a meeting and a legacy scene whose
 * characters are exactly the projected cast, in resident id order (character
 * `i` is `cast[i]`). The archive is checked, never rewritten; the scene's
 * offstage cast keeps its bonds unchanged.
 */
export function openEncounter(input: OpenEncounterInput): Result<EncounterState, EncounterError> {
  const projection = projectEncounterParticipants(input.foundation, input.visits, {
    meetingId: input.meetingId,
    at: input.at,
  });
  if (!projection.ok) return projection;
  const invalid = validateScene(projection.value, input.scene);
  if (invalid !== null) return err(invalid);
  const archive = input.archive ?? emptyVillageArchive();
  const checked = checkVillageArchive(archive);
  if (!checked.ok) return err({ code: "ARCHIVE_ERROR", archive: checked.error });
  return ok({
    formatVersion: ENCOUNTER_FORMAT_VERSION,
    projection: projection.value,
    scene: input.scene,
    archive: checked.value,
    instant: input.at,
    nextInstant: input.at,
    decided: null,
    pending: { ticks: 0, bodySeconds: 0 },
    facts: [],
    applied: [],
  });
}

function actResolvedOf(events: readonly EngineEvent[]): ActResolved | undefined {
  return events.find((event): event is ActResolved => event.kind === "ActResolved");
}

function silenceOf(events: readonly EngineEvent[]): Silence | undefined {
  return events.find((event): event is Silence => event.kind === "Silence");
}

function listenersAtEmission(
  projection: EncounterProjection,
  act: ActResolved,
): Result<readonly EncounterListener[], EncounterError> {
  const listeners: EncounterListener[] = [];
  for (const listener of act.listeners) {
    const resident = encounterResidentOf(projection, listener.id);
    if (resident === null) {
      return err({ code: "INVALID_CAST", character: listener.id });
    }
    listeners.push({
      character: listener.id,
      resident,
      perspective: listener.perspective,
    });
  }
  return ok(listeners);
}

interface ActDecision {
  readonly act: ActResolved;
  readonly listeners: readonly EncounterListener[];
  readonly archiveFact: VillageFactId;
}

function decidedOfAct(
  encounter: EncounterState,
  plan: TickPlan,
  decision: ActDecision,
): EncounterDecided {
  return {
    kind: "ACT",
    at: encounter.instant,
    tick: decision.act.tick,
    ticks: plan.ticks,
    executedTicks: 0,
    fact: decision.act.fact,
    archiveFact: decision.archiveFact,
    author: decision.act.author,
    resident: encounterResidentOf(encounter.projection, decision.act.author),
    label: decision.act.label,
    listeners: decision.listeners,
    pace: plan.pace,
    lying: plan.lying,
  };
}

function actFactOf(encounter: EncounterState, decision: ActDecision): EncounterActFact {
  const resident = encounterResidentOf(encounter.projection, decision.act.author);
  if (resident === null) {
    throw new RangeError("the act author is not in the cast");
  }
  return {
    kind: "ACT",
    at: encounter.instant,
    tick: decision.act.tick,
    fact: decision.act.fact,
    archiveFact: decision.archiveFact,
    author: decision.act.author,
    resident,
    label: decision.act.label,
    ticks: decision.act.ticks,
    listeners: decision.listeners,
  };
}

function decideAct(
  encounter: EncounterState,
  events: readonly EngineEvent[],
  plan: TickPlan,
  nextInstant: Instant,
): Result<EncounterState, EncounterError> {
  const act = actResolvedOf(events);
  if (act === undefined) return err({ code: "INVALID_ENCOUNTER", field: "decision" });
  const mapped = listenersAtEmission(encounter.projection, act);
  if (!mapped.ok) return mapped;
  const speech = actEntry(rulesOf(encounter.scene), act.label.act).speech;
  const recorded = recordEncounterAct(encounter.archive, encounter.projection, {
    at: encounter.instant,
    label: act.label,
    speech,
    author: act.author,
    ticks: act.ticks,
    listeners: mapped.value,
  });
  if (!recorded.ok) return recorded;
  const decision: ActDecision = {
    act,
    listeners: mapped.value,
    archiveFact: recorded.value.fact,
  };
  return ok({
    ...encounter,
    archive: recorded.value.archive,
    nextInstant,
    decided: decidedOfAct(encounter, plan, decision),
    pending: { ticks: plan.ticks, bodySeconds: encounter.pending.bodySeconds },
    facts: [...encounter.facts, actFactOf(encounter, decision)],
  });
}

function silenceDecided(
  silence: Silence,
  plan: TickPlan,
  archiveFact: VillageFactId,
  at: Instant,
): EncounterDecided {
  return {
    kind: "SILENCE",
    at,
    tick: silence.tick,
    ticks: plan.ticks,
    executedTicks: 0,
    fact: null,
    archiveFact,
    author: null,
    resident: null,
    label: null,
    listeners: [],
    pace: plan.pace,
    lying: plan.lying,
  };
}

function decideSilence(
  encounter: EncounterState,
  silence: Silence,
  plan: TickPlan,
  nextInstant: Instant,
): Result<EncounterState, EncounterError> {
  const until = plusInstant(encounter.instant, plan.ticks * TICK_SECONDS);
  const recorded = recordEncounterSilence(encounter.archive, encounter.projection, {
    at: encounter.instant,
    until,
    silentTicks: silence.silentTicks,
  });
  if (!recorded.ok) return recorded;
  const fact: EncounterSilenceFact = {
    kind: "SILENCE",
    at: encounter.instant,
    tick: silence.tick,
    silentTicks: silence.silentTicks,
    archiveFact: recorded.value.fact,
  };
  return ok({
    ...encounter,
    archive: recorded.value.archive,
    nextInstant,
    decided: silenceDecided(silence, plan, recorded.value.fact, encounter.instant),
    pending: { ticks: plan.ticks, bodySeconds: encounter.pending.bodySeconds },
    facts: [...encounter.facts, fact],
  });
}

function parsedInput(input: EngineInput | null): Result<EngineInput | null, EncounterError> {
  if (input === null) return ok(null);
  const parsed = engineInputSchema.safeParse(input);
  if (!parsed.success) {
    const issue = parsed.error.issues[0];
    return err({ code: "INVALID_INPUT", field: issue?.path.join(".") || "input" });
  }
  return ok(parsed.data);
}

/**
 * Resolves the next decision point of the encounter (legacy `beginStep`): the
 * act or silence is decided and emitted at the current instant, its hearers at
 * emission are frozen, and its ticks stay pending with the next instant. No
 * tick runs here, so the continuation is serializable between decision and
 * ticks. While the player in `MANUAL` is awaited the state only changes to wait.
 */
export function decideEncounter(
  encounter: EncounterState,
  input: EngineInput | null = null,
): Result<EncounterDecisionResult, EncounterError> {
  const unsupported = versionError(encounter);
  if (unsupported !== null) return err(unsupported);
  if (encounter.pending.ticks > 0) return err({ code: "ALREADY_DECIDED" });
  const parsed = parsedInput(input);
  if (!parsed.ok) return parsed;
  const pending = beginStep(encounter.scene, parsed.value);
  if (!pending.ok) {
    return err({ code: "STEP_ERROR", step: { code: pending.error.code } });
  }
  if (pending.value.kind === "AWAITING") {
    return ok({
      encounter: { ...encounter, scene: pending.value.state },
      events: [],
      draws: pending.value.draws,
    });
  }
  const { state, events, draws, plan } = pending.value;
  const nextInstant = plusInstant(encounter.instant, plan.ticks * TICK_SECONDS);
  const silence = silenceOf(events);
  const decided =
    silence === undefined
      ? decideAct(encounter, events, plan, nextInstant)
      : decideSilence(encounter, silence, plan, nextInstant);
  if (!decided.ok) return decided;
  return ok({ encounter: { ...decided.value, scene: state }, events, draws });
}

/**
 * Checks a stored continuation: version, pending consistency and the next
 * instant. A valid continuation comes back unchanged.
 */
export function checkEncounter(encounter: EncounterState): Result<EncounterState, EncounterError> {
  const unsupported = versionError(encounter);
  if (unsupported !== null) return err(unsupported);
  if (encounter.pending.ticks < 0 || !Number.isSafeInteger(encounter.pending.ticks)) {
    return err({ code: "INVALID_ENCOUNTER", field: "pending.ticks" });
  }
  if (encounter.pending.bodySeconds < 0) {
    return err({ code: "INVALID_ENCOUNTER", field: "pending.bodySeconds" });
  }
  const expected = plusInstant(encounter.instant, encounter.pending.ticks * TICK_SECONDS);
  if (encounter.nextInstant !== expected) {
    return err({ code: "INVALID_ENCOUNTER", field: "nextInstant" });
  }
  return ok(encounter);
}
