/** The worker's view of the current decision point (overview §6.2). */
import type { CharacterId, EngineEvent, Fact, SceneState, Session } from "@ai-fantasy/engine";

import { playerInputOf } from "./player-context.ts";
import type { PlayerMenu, PresentationEvent, SceneView } from "./scene-protocol.ts";

function describeFact(state: SceneState, fact: Fact): PlayerMenu["facts"][number] {
  const { id, secret } = fact;
  const { historyEvents, acts } = state.world.presets;
  if (fact.kind === "ACT") {
    const description = acts.find(({ id }) => id === fact.label.act)?.name ?? fact.label.act;
    return { id, secret, description, topic: fact.label.topic };
  }
  const description = historyEvents.find(({ id }) => id === fact.event)?.name ?? fact.event;
  return { id, secret, description, topic: null };
}

function menuOf(state: SceneState, id: CharacterId): PlayerMenu {
  const player = state.characters.find((character) => character.id === id);
  const known = new Set(player?.memories.map(({ fact }) => fact));
  return {
    facts: state.facts
      .filter((fact) => known.has(fact.id))
      .map((fact) => describeFact(state, fact)),
    obligations: state.obligations
      .filter(({ debtor }) => debtor === id)
      .map(({ fact, creditor, act, topic }) => ({ fact, creditor, act, topic })),
  };
}

function playerOf(state: SceneState): SceneView["player"] {
  const { player } = state.world;
  if (player === null || !state.characters.some(({ id }) => id === player)) {
    return null;
  }
  return {
    id: player,
    mode: state.control,
    awaiting: state.awaiting?.player === player,
    leaving: state.turns.leaving.includes(player),
  };
}

/** A small view of a session for the scene screen. */
export function sceneViewOf(session: Session, hash: string, generation?: number): SceneView {
  const { state, steps } = session;
  const player = playerOf(state);
  const menu = player?.awaiting ? menuOf(state, player.id) : null;
  const playerInput =
    generation === undefined || menu === null
      ? undefined
      : playerInputOf(session, generation, menu);
  return {
    tick: state.tick,
    steps,
    hash,
    characters: state.characters.map(({ id, cell }) => ({ id, cell })),
    player,
    ended: state.ended,
    menu,
    ...(playerInput === undefined ? {} : { playerInput }),
  };
}

/** Events the transcript displays, in the same order as the engine emits them. */
export function presentationEvents(events: readonly EngineEvent[]): PresentationEvent[] {
  return events.flatMap((event): PresentationEvent[] => {
    switch (event.kind) {
      case "ActResolved": {
        const { kind, tick, fact, author, label } = event;
        return [{ kind, tick, fact, author, label }];
      }
      case "CharacterLeft": {
        const { kind, tick, character } = event;
        return [{ kind, tick, character }];
      }
      default:
        return [];
    }
  });
}
