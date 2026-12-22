/**
 * Advancing the ticks of an act or of a silence (simulation-model §16 step 6).
 * In each tick, for everyone present: movement (6.1), body, emotions, light,
 * tags, threat and drives (6.2 to 6.4), signals (6.5), the obligations that
 * completed 12 ticks become ignored (6.6), and whoever is leaving and stands on
 * an exit leaves the slice (6.7). One drawer per tick: the first tick shares the
 * drawer of the decision point; each next tick opens its own from the state the
 * previous one finished (simulation-model §15).
 */
import { finalizeDeltas, applyDeltas } from "../acts/deltas.ts";
import { ignoringDeltas } from "../acts/appraisal-actor.ts";
import { expireObligations, type Obligation } from "../acts/obligations.ts";
import type { CharacterState } from "../character/state.ts";
import { statusTick, type TickPace } from "../character/tick.ts";
import { rememberCharacter } from "../continuity/character.ts";
import { compareIds, type CharacterId } from "../domain/ids.ts";
import { itemAt } from "../domain/lookup.ts";
import type { DrawRecord, Drawer } from "../rng/drawer.ts";
import { signalsTick } from "../signals/tick.ts";
import { moveTick, type Occupant } from "../space/movement.ts";
import { noteReachedGoals } from "../turns/state.ts";
import { statusChanges, type EngineEvent } from "./events.ts";
import { withObligations, type SceneState, type Walker } from "./state.ts";
import { drawerAt, gridOf, presentIds } from "./view.ts";

/** How the ticks of an act or of a silence go. */
export interface TickPlan {
  /** How many ticks: the cost of the act, or 1 for a silence. */
  readonly ticks: number;
  /** What fills them (simulation-model §5.2): silence, or the act and who it interests. */
  readonly pace: TickPace;
  /** Who is telling a lie during them: the author of an act with `isFalse` (simulation-model §7). */
  readonly lying: readonly CharacterId[];
}

/** The state after the ticks, with their events and draws. */
export interface Advanced {
  readonly state: SceneState;
  readonly events: readonly EngineEvent[];
  readonly draws: readonly DrawRecord[];
}

/** One tick: the state after it and its events. */
interface TickOutcome {
  readonly state: SceneState;
  readonly events: readonly EngineEvent[];
}

function occupantOf(character: CharacterState, walkers: readonly Walker[]): Occupant {
  const walker = walkers.find((each) => each.id === character.id);
  return walker === undefined
    ? { id: character.id, cell: character.cell, progress: 0 }
    : { id: character.id, cell: character.cell, goal: walker.goal, progress: walker.progress };
}

/** Sub-step 6.1: who has a destination walks; who entered a cell this tick. */
function walk(state: SceneState): { readonly state: SceneState; readonly walked: CharacterId[] } {
  if (state.walkers.length === 0) {
    return { state, walked: [] };
  }
  const moved = moveTick(
    gridOf(state),
    state.characters.map((character) => occupantOf(character, state.walkers)),
  );
  const cellOf = (id: CharacterId) => moved.find((occupant) => occupant.id === id)?.cell;
  const walked = state.characters
    .filter((character) => cellOf(character.id) !== character.cell)
    .map((character) => character.id);
  const characters = state.characters.map((character) => ({
    ...character,
    cell: cellOf(character.id) ?? character.cell,
  }));
  const walkers = moved.flatMap((occupant) =>
    occupant.goal === undefined
      ? []
      : [{ id: occupant.id, goal: occupant.goal, progress: occupant.progress }],
  );
  return { state: { ...state, characters, walkers }, walked };
}

/** Sub-steps 6.2 to 6.4, then who reached its goal in the update (simulation-model §11). */
function live(state: SceneState, tick: number, plan: TickPlan, walked: readonly CharacterId[]) {
  const characters = statusTick(state.characters, {
    scene: state.world.scene,
    tick,
    pace: plan.pace,
    walked,
  });
  const turns = noteReachedGoals(state.turns, state.characters, characters, presentIds(state));
  return { ...state, characters, turns };
}

/** Sub-step 6.5: the signals of the tick. */
function signal(drawer: Drawer, state: SceneState, tick: number, plan: TickPlan): TickOutcome {
  const result = signalsTick(drawer, state.characters, {
    scene: state.world.scene,
    tick,
    signals: state.world.presets.signals,
    lying: plan.lying,
  });
  return { state: { ...state, characters: result.characters }, events: result.events };
}

/**
 * The creditor of each obligation in `ended` takes the effects of being ignored
 * (simulation-model §10), one obligation at a time, in the order they were
 * pending; a creditor no longer present takes nothing.
 */
function ignore(state: SceneState, tick: number, ended: readonly Obligation[]): TickOutcome {
  const events: EngineEvent[] = [];
  const characters = ended.reduce<readonly CharacterState[]>((current, obligation) => {
    const deltas = finalizeDeltas(ignoringDeltas(current, [obligation]));
    events.push(...statusChanges({ tick, fact: obligation.fact, cause: "IGNORED" }, deltas));
    return applyDeltas(current, deltas);
  }, state.characters);
  return { state: { ...state, characters }, events };
}

/** Sub-step 6.6: the obligations that completed 12 ticks end ignored (invariant 12). */
function expire(state: SceneState, tick: number): TickOutcome {
  const { pending, ended } = expireObligations(state.obligations, tick);
  if (ended.length === 0) {
    return { state, events: [] };
  }
  const ignored = ignore(
    state,
    tick,
    ended.map(({ obligation }) => obligation),
  );
  return { state: withObligations(ignored.state, pending), events: ignored.events };
}

/**
 * Sub-step 6.7: whoever is leaving and stands on an exit leaves the slice, by
 * id. It takes its obligations along: those it owed end ignored (its creditors
 * take the effects), those owed to it end with no effect.
 */
function leave(state: SceneState, tick: number): TickOutcome {
  const grid = gridOf(state);
  const gone = state.characters.filter(
    (character) => state.turns.leaving.includes(character.id) && itemAt(grid.exits, character.cell),
  );
  if (gone.length === 0) {
    return { state, events: [] };
  }
  const left = (id: CharacterId) => gone.some((character) => character.id === id);
  const involved = (owed: Obligation) => left(owed.debtor) || left(owed.creditor);
  const remaining: SceneState = {
    ...state,
    characters: state.characters.filter((character) => !left(character.id)),
    offstage: [...state.offstage, ...gone.map(rememberCharacter)].sort((a, b) =>
      compareIds(a.id, b.id),
    ),
    walkers: state.walkers.filter((walker) => !left(walker.id)),
    turns: { ...state.turns, leaving: state.turns.leaving.filter((id) => !left(id)) },
  };
  const ignored = ignore(remaining, tick, state.obligations.filter(involved));
  const pending = state.obligations.filter((owed) => !involved(owed));
  const departures = gone.map((character): EngineEvent => ({
    kind: "CharacterLeft",
    tick,
    character: character.id,
    cell: character.cell,
  }));
  return {
    state: withObligations(ignored.state, pending),
    events: [...departures, ...ignored.events],
  };
}

/** One tick of the world (simulation-model §16 step 6), on the drawer of `tick`. */
function runTick(drawer: Drawer, state: SceneState, tick: number, plan: TickPlan): TickOutcome {
  const walked = walk(state);
  const lived = live(walked.state, tick, plan, walked.walked);
  const signalled = signal(drawer, lived, tick, plan);
  const expired = expire(signalled.state, tick);
  const left = leave(expired.state, tick);
  return { state: left.state, events: [...signalled.events, ...expired.events, ...left.events] };
}

/**
 * One tick of `plan` at `tick`, opening its drawer from the rng of `state`
 * (simulation-model §15 and §16 step 6). The state comes back at the next tick,
 * with the events and draws of this tick only.
 */
export function advanceTick(state: SceneState, tick: number, plan: TickPlan): Advanced {
  const drawer = drawerAt(state, tick);
  const outcome = runTick(drawer, state, tick, plan);
  const finished = drawer.finish();
  return {
    state: { ...outcome.state, rng: finished.rng, tick: tick + 1 },
    events: outcome.events,
    draws: finished.records,
  };
}

/**
 * Advances `plan.ticks` ticks from the decision point of `state.tick`
 * (simulation-model §16 step 6). The decision point has already finished its
 * own drawer, so each tick opens its drawer from the rng of the state before
 * it; the state comes back at the tick of the next decision point, with the
 * draws of every tick in order.
 */
export function advanceTicks(state: SceneState, plan: TickPlan): Advanced {
  let current = state;
  const events: EngineEvent[] = [];
  const draws: DrawRecord[] = [];
  for (let offset = 0; offset < plan.ticks; offset += 1) {
    const outcome = advanceTick(current, state.tick + offset, plan);
    current = outcome.state;
    events.push(...outcome.events);
    draws.push(...outcome.draws);
  }
  return { state: current, events, draws };
}
