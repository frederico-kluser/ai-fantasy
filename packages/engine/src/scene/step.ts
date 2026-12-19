/**
 * The step of the engine (overview §3.2, simulation-model §16): each call
 * resolves one decision point. 1, the input; 2, a departure acts at once; 3,
 * who acts, or a tick of silence; 4, the player in `MANUAL` is awaited and
 * nothing advances; 5, the act is resolved; 6, the ticks advance; 7, the end
 * of the slice; 8, the events and the hash. Pure: the state given is never
 * changed, and the same state and input always give the same result.
 *
 * `beginStep` stops after step 5 (or after step 4): the act or silence is
 * decided, its facts and consequences are applied and its ticks stay pending.
 * `step` finishes it with `advanceTicks` and the end-of-slice check, which is
 * what the embedded village encounter runs tick by tick.
 */
import { answeredObligation } from "../acts/obligations.ts";
import type { ActError } from "../acts/validate.ts";
import { owedBands } from "../decision/bands.ts";
import { generateCandidates } from "../decision/candidates.ts";
import { chooseAct } from "../decision/choice.ts";
import type { CharacterId } from "../domain/ids.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { DrawRecord, Drawer } from "../rng/drawer.ts";
import { pickActor } from "../turns/actor.ts";
import { decideDepartures } from "../turns/departures.ts";
import { checkSliceEnd } from "../turns/end.ts";
import { afterSilence, startLeaving, takeTurn } from "../turns/state.ts";
import { resolveSceneAct, type SceneAct } from "./act.ts";
import type { EngineEvent } from "./events.ts";
import type { EngineInput } from "./input.ts";
import { sceneHash, type SceneState } from "./state.ts";
import { advanceTicks, type TickPlan } from "./ticks.ts";
import { captureChoice, captureTurn, type Capture, type ObservedStep } from "./trace.ts";
import { directedHistory } from "../decision/directed-history.ts";
import { decisionSceneOf, departureInputOf, drawerAt, isPresent, turnInputOf } from "./view.ts";

/** Why `step` refused an input; the state given stays as it was. */
export type StepError =
  | { readonly code: "SCENE_ENDED" }
  /** A `PLAYER_ACT` came while the engine was not waiting for the player. */
  | { readonly code: "NOT_AWAITING" }
  /** `TAKE_TURN` or `SET_CONTROL` for a character that is not the player's, in the scene. */
  | { readonly code: "NOT_THE_PLAYER"; readonly characterId: CharacterId }
  /** The player's act is not valid here (dialogue-acts §1, "ato inválido: …"). */
  | { readonly code: "INVALID_ACT"; readonly error: ActError };

/** The player whose act the engine waits for (simulation-model §16 step 4). */
export interface AwaitedInput {
  readonly kind: "PLAYER_ACT";
  readonly characterId: CharacterId;
}

/** The result of one step (overview §3.2). */
export interface StepResult {
  readonly state: SceneState;
  /** What happened, in order (see `EngineEvent`). */
  readonly events: readonly EngineEvent[];
  /** The draws of the step, in order (simulation-model §15). */
  readonly draws: readonly DrawRecord[];
  /** The player awaited, or `null`: nothing advances until its act or its control changes. */
  readonly awaiting: AwaitedInput | null;
  readonly ended: boolean;
  /** The hash of the state after the step (see `sceneHash`). */
  readonly hash: string;
}

/**
 * A decision point before its ticks: the act (or the silence) of steps 1 to 5
 * is resolved, its semantics already applied, and its ticks stay pending. The
 * decision drawer is finished and its rng is in the state.
 */
export interface PendingTicks {
  readonly kind: "TICKS";
  readonly state: SceneState;
  readonly events: readonly EngineEvent[];
  readonly draws: readonly DrawRecord[];
  readonly plan: TickPlan;
}

/** A decision point that only waits for the player in `MANUAL` (step 4). */
export interface PendingAwaiting {
  readonly kind: "AWAITING";
  readonly state: SceneState;
  readonly draws: readonly DrawRecord[];
  readonly awaiting: AwaitedInput;
}

/** A decision point stopped before its ticks (`beginStep`). */
export type PendingStep = PendingTicks | PendingAwaiting;

/** Where the step goes once the input is applied. */
type Entry =
  | { readonly kind: "DECIDE"; readonly state: SceneState }
  | { readonly kind: "WAIT"; readonly state: SceneState }
  | { readonly kind: "PLAYER_ACT"; readonly state: SceneState; readonly act: SceneAct }
  | { readonly kind: "AUTO"; readonly state: SceneState; readonly actor: CharacterId };

function playerCheck(state: SceneState, id: CharacterId): Result<CharacterId, StepError> {
  const isPlayer = state.world.player === id && isPresent(state, id);
  return isPlayer ? ok(id) : err({ code: "NOT_THE_PLAYER", characterId: id });
}

/**
 * `SET_CONTROL` and `TAKE_TURN`, which only the player's character takes. A
 * request to speak while the engine already waits for the player changes
 * nothing: the turn is already its own.
 */
function applyPlayerInput(
  state: SceneState,
  input: Extract<EngineInput, { kind: "SET_CONTROL" | "TAKE_TURN" }>,
): Result<SceneState, StepError> {
  const player = playerCheck(state, input.characterId);
  if (!player.ok) {
    return player;
  }
  if (input.kind === "SET_CONTROL") {
    return ok({ ...state, control: input.mode });
  }
  return ok(
    state.awaiting === null ? { ...state, turns: takeTurn(state.turns, player.value) } : state,
  );
}

/** Step 1 for the inputs that only change the state (all but `PLAYER_ACT`). */
function applyInput(state: SceneState, input: EngineInput | null): Result<SceneState, StepError> {
  switch (input?.kind) {
    case undefined:
    case "PLAYER_ACT":
      return ok(state);
    case "FORCE_DRAW":
      return ok({
        ...state,
        forced: [{ selector: input.selector, outcome: input.outcome }, ...state.forced],
      });
    case "SET_DRAW_MODE":
      return ok({ ...state, drawMode: input.mode });
    case "SET_CONTROL":
    case "TAKE_TURN":
      return applyPlayerInput(state, input);
  }
}

/**
 * Where a paused decision point goes: the player's act goes straight to step 5;
 * switching the player to `AUTO` lets the engine choose its act now; any other
 * input only changes the state, and the engine keeps waiting.
 */
function resume(state: SceneState, input: EngineInput | null, player: CharacterId): Entry {
  const resumed = { ...state, awaiting: null };
  if (input?.kind === "PLAYER_ACT") {
    return { kind: "PLAYER_ACT", state: resumed, act: { author: player, label: input.act } };
  }
  return state.control === "AUTO"
    ? { kind: "AUTO", state: resumed, actor: player }
    : { kind: "WAIT", state };
}

function enter(state: SceneState, input: EngineInput | null): Result<Entry, StepError> {
  const applied = applyInput(state, input);
  if (!applied.ok) {
    return applied;
  }
  const { awaiting } = state;
  if (awaiting !== null) {
    return ok(resume(applied.value, input, awaiting.player));
  }
  return input?.kind === "PLAYER_ACT"
    ? err({ code: "NOT_AWAITING" })
    : ok({ kind: "DECIDE", state: applied.value });
}

/** The player awaited of `state`; a state without one is a programming error. */
function awaitedOf(state: SceneState): AwaitedInput {
  const player = state.awaiting?.player;
  if (player === undefined) {
    throw new RangeError("waiting needs the player awaited");
  }
  return { kind: "PLAYER_ACT", characterId: player };
}

/** A paused decision point (step 4): the state, maybe with its draws, waiting for the player. */
function waiting(state: SceneState, draws: readonly DrawRecord[]): StepResult {
  return {
    state,
    events: [],
    draws,
    awaiting: awaitedOf(state),
    ended: false,
    hash: sceneHash(state),
  };
}

/** Steps 7 and 8: the end of the slice, then the events and the hash. */
export function finishStep(
  state: SceneState,
  events: readonly EngineEvent[],
  draws: readonly DrawRecord[],
): StepResult {
  const end = checkSliceEnd(state.characters.length, state.turns.silentTicks);
  if (end === null) {
    return { state, events, draws, awaiting: null, ended: false, hash: sceneHash(state) };
  }
  const ended = { ...state, ended: end };
  const event: EngineEvent = { kind: "SceneEnded", tick: state.tick, reason: end };
  return {
    state: ended,
    events: [...events, event],
    draws,
    awaiting: null,
    ended: true,
    hash: sceneHash(ended),
  };
}

/**
 * Resolves an act at the decision point and finishes the decision drawer, so
 * its ticks stay pending on the rng the decision left.
 */
function actPending(
  drawer: Drawer,
  state: SceneState,
  act: SceneAct,
): Result<PendingTicks, StepError> {
  const resolved = resolveSceneAct(drawer, state, act);
  if (!resolved.ok) {
    return err({ code: "INVALID_ACT", error: resolved.error });
  }
  const finished = drawer.finish();
  return ok({
    kind: "TICKS",
    state: { ...resolved.value.state, rng: finished.rng },
    events: resolved.value.events,
    draws: finished.records,
    plan: resolved.value.plan,
  });
}

/** The act of a character in `AUTO` (simulation-model §10), with its pending ticks. */
function chooseFor(drawer: Drawer, state: SceneState, actor: CharacterId, trace?: Capture) {
  const bands = owedBands(drawer, {
    debtor: actor,
    control: "AUTO",
    characters: state.characters,
    facts: state.facts,
    obligations: state.obligations,
    objects: state.world.presets.requestObjects,
    privacy: state.world.privacy,
    drawn: state.bands,
  });
  const context = decisionSceneOf(state, actor, bands);
  const scene = { ...context, directedHistory: directedHistory(context) };
  const candidates = generateCandidates(scene);
  const choice = chooseAct(drawer, scene, candidates);
  if (trace !== undefined) {
    captureChoice(trace, scene, choice, candidates);
  }
  const { label } = choice.chosen.candidate;
  const answered = answeredObligation(state.obligations, actor, label);
  const owed = bands.find((band) => band.fact === answered?.fact && band.debtor === actor);
  return { state: { ...state, bands }, act: { author: actor, label, band: owed?.band } };
}

/** The act the engine chose for a character in `AUTO`, which is always valid. */
function autoActPending(
  drawer: Drawer,
  state: SceneState,
  actor: CharacterId,
  trace?: Capture,
): PendingTicks {
  const chosen = chooseFor(drawer, state, actor, trace);
  const result = actPending(drawer, chosen.state, chosen.act);
  if (!result.ok) {
    throw new RangeError(
      `the engine chose an invalid act for ${actor}: ${JSON.stringify(result.error)}`,
    );
  }
  return result.value;
}

/** A tick of silence (simulation-model §11 item 3): nobody acts. */
function silencePending(drawer: Drawer, state: SceneState): PendingTicks {
  const turns = afterSilence(state.turns);
  const finished = drawer.finish();
  const event: EngineEvent = { kind: "Silence", tick: state.tick, silentTicks: turns.silentTicks };
  return {
    kind: "TICKS",
    state: { ...state, turns, rng: finished.rng },
    events: [event],
    draws: finished.records,
    plan: { ticks: 1, pace: { kind: "SILENCE" }, lying: [] },
  };
}

/** Steps 2 to 5 of a decision point. */
function decidePending(state: SceneState, trace?: Capture): PendingStep {
  const drawer = drawerAt(state, state.tick);
  const departure = decideDepartures(drawer, departureInputOf(state));
  if (departure.kind === "LEAVE") {
    if (trace !== undefined) {
      trace.route = "DEPARTURE";
    }
    const leaving = { ...state, turns: startLeaving(state.turns, departure.character) };
    return autoActPendingOf(
      actPending(drawer, leaving, { author: departure.character, label: departure.label }),
    );
  }
  const turnInput = turnInputOf(state);
  const pick = pickActor(drawer, turnInput);
  if (trace !== undefined) {
    captureTurn(trace, turnInput, pick);
  }
  switch (pick.kind) {
    case "SILENCE":
      return silencePending(drawer, state);
    case "ACT":
      return autoActPending(drawer, state, pick.actor, trace);
    case "AWAIT_PLAYER": {
      const { rng, records } = drawer.finish();
      const awaiting = { player: pick.player, interruption: pick.interruption };
      const next = { ...state, rng, awaiting };
      return {
        kind: "AWAITING",
        state: next,
        draws: records,
        awaiting: { kind: "PLAYER_ACT", characterId: pick.player },
      };
    }
  }
}

/** The result of an act the engine made (a departure), which is always valid. */
function autoActPendingOf(pending: Result<PendingTicks, StepError>): PendingTicks {
  if (!pending.ok) {
    throw new RangeError(`the engine made an invalid act: ${JSON.stringify(pending.error)}`);
  }
  return pending.value;
}

function runPending(entry: Entry, trace?: Capture): Result<PendingStep, StepError> {
  switch (entry.kind) {
    case "DECIDE":
      return ok(decidePending(entry.state, trace));
    case "WAIT":
      if (trace !== undefined) {
        trace.route = "WAIT";
      }
      return ok({
        kind: "AWAITING",
        state: entry.state,
        draws: [],
        awaiting: awaitedOf(entry.state),
      });
    case "PLAYER_ACT":
      if (trace !== undefined) {
        trace.route = "MANUAL";
      }
      return actPending(drawerAt(entry.state, entry.state.tick), entry.state, entry.act);
    case "AUTO":
      return ok(
        autoActPending(drawerAt(entry.state, entry.state.tick), entry.state, entry.actor, trace),
      );
  }
}

/**
 * Resolves a decision point only up to step 5: the input is applied, the act
 * or the silence is decided with its semantics emitted, and its ticks stay
 * pending (`TICKS`), or the player in `MANUAL` is awaited (`AWAITING`). The
 * encounter adapter uses this to expose a continuation that can be serialized
 * between the decision and its ticks; `step` is the same call followed by
 * `advanceTicks` and `finishStep`.
 *
 * @returns the pending decision, or why the input was refused (the state stays as it was).
 */
export function beginStep(
  state: SceneState,
  input: EngineInput | null = null,
  trace?: Capture,
): Result<PendingStep, StepError> {
  if (state.ended !== null) {
    return err({ code: "SCENE_ENDED" });
  }
  const entry = enter(state, input);
  return entry.ok ? runPending(entry.value, trace) : entry;
}

/**
 * Resolves one decision point of the scene (simulation-model §16). Without an
 * input, the engine picks who acts; with one, it is applied first (step 1).
 * While the player in `MANUAL` is awaited, only its `PLAYER_ACT` (or switching
 * it to `AUTO`) moves the scene: any other input changes the state and the
 * engine keeps waiting (the world waits).
 *
 * @returns the step, or why the input was refused (the state stays as it was).
 * @example
 * const first = step(created.state);
 * const next = first.ok && first.value.awaiting ? step(first.value.state, { kind: "PLAYER_ACT", act }) : first;
 */
export function step(
  state: SceneState,
  input: EngineInput | null = null,
): Result<StepResult, StepError> {
  return stepInternal(state, input);
}

/** Resolves the same step with a passive trace alongside its canonical result. */
export function stepWithTrace(
  state: SceneState,
  input: EngineInput | null = null,
): Result<ObservedStep, StepError> {
  const capture: Capture = { route: "TURN", turn: [], choice: null };
  const result = stepInternal(state, input, capture);
  return result.ok
    ? ok({ result: result.value, trace: { version: 1, tick: state.tick, ...capture } })
    : result;
}

function stepInternal(
  state: SceneState,
  input: EngineInput | null,
  trace?: Capture,
): Result<StepResult, StepError> {
  const pending = beginStep(state, input, trace);
  if (!pending.ok) {
    return pending;
  }
  if (pending.value.kind === "AWAITING") {
    return ok(waiting(pending.value.state, pending.value.draws));
  }
  const advanced = advanceTicks(pending.value.state, pending.value.plan);
  return ok(
    finishStep(
      advanced.state,
      [...pending.value.events, ...advanced.events],
      [...pending.value.draws, ...advanced.draws],
    ),
  );
}
