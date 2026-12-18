/**
 * The step of the engine (overview §3.2, simulation-model §16): each call
 * resolves one decision point. 1, the input; 2, a departure acts at once; 3,
 * who acts, or a tick of silence; 4, the player in `MANUAL` is awaited and
 * nothing advances; 5, the act is resolved; 6, the ticks advance; 7, the end
 * of the slice; 8, the events and the hash. Pure: the state given is never
 * changed, and the same state and input always give the same result.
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
import { advanceTicks } from "./ticks.ts";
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

/** Steps 7 and 8: the end of the slice, then the events and the hash. */
function finish(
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

/** A paused decision point (step 4): the state, maybe with its draws, waiting for the player. */
function waiting(state: SceneState, draws: readonly DrawRecord[]): StepResult {
  const player = state.awaiting?.player;
  if (player === undefined) {
    throw new RangeError("waiting needs the player awaited");
  }
  const awaiting: AwaitedInput = { kind: "PLAYER_ACT", characterId: player };
  return { state, events: [], draws, awaiting, ended: false, hash: sceneHash(state) };
}

/** Steps 5 to 8 for `act`, on the drawer of the decision point. */
function actNow(drawer: Drawer, state: SceneState, act: SceneAct): Result<StepResult, StepError> {
  const resolved = resolveSceneAct(drawer, state, act);
  if (!resolved.ok) {
    return err({ code: "INVALID_ACT", error: resolved.error });
  }
  const advanced = advanceTicks(drawer, resolved.value.state, resolved.value.plan);
  return ok(finish(advanced.state, [...resolved.value.events, ...advanced.events], advanced.draws));
}

/**
 * The act of a character in `AUTO` (simulation-model §10): the bands of the
 * requests it owes are drawn first (dialogue-acts §8.2), then its act is chosen
 * among its candidates; the band of the request it answers goes with the act.
 */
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
    captureChoice(trace, scene, choice, candidates.length);
  }
  const { label } = choice.chosen.candidate;
  const answered = answeredObligation(state.obligations, actor, label);
  const owed = bands.find((band) => band.fact === answered?.fact && band.debtor === actor);
  return { state: { ...state, bands }, act: { author: actor, label, band: owed?.band } };
}

/** The act the engine chose for a character in `AUTO`, which is always valid. */
function autoAct(
  drawer: Drawer,
  state: SceneState,
  actor: CharacterId,
  trace?: Capture,
): StepResult {
  const chosen = chooseFor(drawer, state, actor, trace);
  const result = actNow(drawer, chosen.state, chosen.act);
  if (!result.ok) {
    throw new RangeError(
      `the engine chose an invalid act for ${actor}: ${JSON.stringify(result.error)}`,
    );
  }
  return result.value;
}

/** A tick of silence (simulation-model §11 item 3): nobody acts. */
function silence(drawer: Drawer, state: SceneState): StepResult {
  const turns = afterSilence(state.turns);
  const advanced = advanceTicks(
    drawer,
    { ...state, turns },
    { ticks: 1, pace: { kind: "SILENCE" }, lying: [] },
  );
  const event: EngineEvent = { kind: "Silence", tick: state.tick, silentTicks: turns.silentTicks };
  return finish(advanced.state, [event, ...advanced.events], advanced.draws);
}

/** Steps 2 to 8 of a decision point. */
function decide(state: SceneState, trace?: Capture): StepResult {
  const drawer = drawerAt(state, state.tick);
  const departure = decideDepartures(drawer, departureInputOf(state));
  if (departure.kind === "LEAVE") {
    if (trace !== undefined) {
      trace.route = "DEPARTURE";
    }
    const leaving = { ...state, turns: startLeaving(state.turns, departure.character) };
    return autoActOf(
      actNow(drawer, leaving, { author: departure.character, label: departure.label }),
    );
  }
  const turnInput = turnInputOf(state);
  const pick = pickActor(drawer, turnInput);
  if (trace !== undefined) {
    captureTurn(trace, turnInput, pick);
  }
  switch (pick.kind) {
    case "SILENCE":
      return silence(drawer, state);
    case "ACT":
      return autoAct(drawer, state, pick.actor, trace);
    case "AWAIT_PLAYER": {
      const { rng, records } = drawer.finish();
      const awaiting = { player: pick.player, interruption: pick.interruption };
      return waiting({ ...state, rng, awaiting }, records);
    }
  }
}

/** The result of an act the engine made (a departure), which is always valid. */
function autoActOf(result: Result<StepResult, StepError>): StepResult {
  if (!result.ok) {
    throw new RangeError(`the engine made an invalid act: ${JSON.stringify(result.error)}`);
  }
  return result.value;
}

function run(entry: Entry, trace?: Capture): Result<StepResult, StepError> {
  switch (entry.kind) {
    case "DECIDE":
      return ok(decide(entry.state, trace));
    case "WAIT":
      if (trace !== undefined) {
        trace.route = "WAIT";
      }
      return ok(waiting(entry.state, []));
    case "PLAYER_ACT":
      if (trace !== undefined) {
        trace.route = "MANUAL";
      }
      return actNow(drawerAt(entry.state, entry.state.tick), entry.state, entry.act);
    case "AUTO":
      return ok(autoAct(drawerAt(entry.state, entry.state.tick), entry.state, entry.actor, trace));
  }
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
  if (state.ended !== null) {
    return err({ code: "SCENE_ENDED" });
  }
  const entry = enter(state, input);
  return entry.ok ? run(entry.value, trace) : entry;
}
