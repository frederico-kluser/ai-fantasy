/**
 * The scene state as each rule reads it (simulation-model §16): the inputs of
 * the turns, the decision and the acts, built from the state of a decision
 * point. Pure readers: nothing here changes the state.
 */
import type { ActRules } from "../acts/rules.ts";
import type { CharacterState } from "../character/state.ts";
import { tickContext, type TickContext } from "../context/scene.ts";
import type { DecisionScene, OwedBand } from "../decision/scene.ts";
import { mediationContext } from "../decision/mediation-evidence.ts";
import type { CharacterId } from "../domain/ids.ts";
import type { Drawer } from "../rng/drawer.ts";
import { createDrawer } from "../rng/drawer.ts";
import type { Grid } from "../space/grid.ts";
import type { TurnInput } from "../turns/actor.ts";
import type { DepartureInput } from "../turns/departures.ts";
import type { PlayerSeat } from "../turns/state.ts";
import type { SceneState } from "./state.ts";

/** The acts and tones the acts rules read. */
export function rulesOf(state: SceneState): ActRules {
  const { acts, tones } = state.world.presets;
  return { acts, tones };
}

/** The grid of the scene. */
export function gridOf(state: SceneState): Grid {
  return state.world.scene.grid;
}

/** The scene at `tick` (simulation-model §3.2): phase, light, sight, noise and present tags. */
export function nowAt(state: SceneState, tick: number): TickContext {
  return tickContext(state.world.scene, tick);
}

/** The drawer of `tick`, from the draw state, mode and forced draws of `state` (simulation-model §15). */
export function drawerAt(state: SceneState, tick: number): Drawer {
  return createDrawer(state.rng, { tick, mode: state.drawMode, forced: state.forced });
}

/** The character `id`, present in the scene. */
export function characterOf(state: SceneState, id: CharacterId): CharacterState {
  const found = state.characters.find((character) => character.id === id);
  if (found === undefined) {
    throw new RangeError(`the character ${id} is not in the scene`);
  }
  return found;
}

/** Whether `id` is present in the scene. */
export function isPresent(state: SceneState, id: CharacterId): boolean {
  return state.characters.some((character) => character.id === id);
}

/** The ids of everyone present, by id. */
export function presentIds(state: SceneState): CharacterId[] {
  return state.characters.map((character) => character.id);
}

/** The player's character and its control, or `null` when there is none in the scene. */
export function playerSeat(state: SceneState): PlayerSeat | null {
  const { player } = state.world;
  return player !== null && isPresent(state, player)
    ? { id: player, control: state.control }
    : null;
}

/** What picking the actor reads (simulation-model §11 items 2 to 5). */
export function turnInputOf(state: SceneState): TurnInput {
  return {
    characters: state.characters,
    player: playerSeat(state),
    turns: state.turns,
    facts: state.facts,
    sliceStart: state.world.sliceStart,
    obligations: state.obligations,
    setting: { grid: gridOf(state), now: nowAt(state, state.tick), tick: state.tick },
  };
}

/** What the leave rule reads at the decision point (simulation-model §11 item 1). */
export function departureInputOf(state: SceneState): DepartureInput {
  const now = nowAt(state, state.tick);
  return {
    grid: gridOf(state),
    now: { phase: now.phase, noise: now.noise },
    weather: state.world.scene.weather.id,
    tick: state.tick,
    characters: state.characters,
    player: playerSeat(state),
    turns: state.turns,
    facts: state.facts,
    sliceStart: state.world.sliceStart,
    obligations: state.obligations,
  };
}

/** What the decision of `author` reads at the decision point (simulation-model §10). */
export function decisionSceneOf(
  state: SceneState,
  author: CharacterId,
  bands: readonly OwedBand[],
): DecisionScene {
  const now = nowAt(state, state.tick);
  const scene: DecisionScene = {
    rules: rulesOf(state),
    objects: state.world.presets.requestObjects,
    grid: gridOf(state),
    now: { noise: now.noise, vision: now.vision, presentTags: now.presentTags },
    author: characterOf(state, author),
    others: state.characters.filter((character) => character.id !== author),
    facts: state.facts,
    sliceStart: state.world.sliceStart,
    tick: state.tick,
    slice: state.world.slice,
    obligations: state.obligations,
    bands,
  };
  return { ...scene, mediation: mediationContext(scene) };
}
