import { MAX_KNOWN_FACTS } from "@ai-fantasy/ai";
import {
  compareIds,
  hearers,
  tickContext,
  type CharacterId,
  type CharacterState,
  type Fact,
  type Session,
} from "@ai-fantasy/engine";

import type { PlayerInputContext } from "./player-line-protocol.ts";
import type { PlayerMenu } from "./scene-protocol.ts";

function peopleOf(fact: Fact): readonly CharacterId[] {
  if (fact.kind === "HISTORY") {
    return [fact.author, fact.subject];
  }
  const targets = fact.label.targets === "GROUP" ? [] : fact.label.targets;
  const topic = fact.label.topic.type === "PERSON" ? [fact.label.topic.person] : [];
  return [fact.author, ...targets, ...topic];
}

function recentFacts(session: Session, speaker: CharacterState, menu: PlayerMenu) {
  const copies = [...speaker.memories].sort(
    (a, b) => b.importance - a.importance || b.fact - a.fact,
  );
  return copies.slice(0, MAX_KNOWN_FACTS).flatMap((copy) => {
    const fact = session.state.facts.find(({ id }) => id === copy.fact);
    const description = menu.facts.find(({ id }) => id === copy.fact);
    return fact === undefined || description === undefined
      ? []
      : [
          {
            ...description,
            perspective: copy.perspective,
            people: peopleOf(fact),
            offenders: [...(copy.falseOffenders ?? fact.offenders)],
          },
        ];
  });
}

/** Projects only the pieces the SOM may read while this session waits for a line. */
export function playerInputOf(
  session: Session,
  generation: number,
  menu: PlayerMenu,
): PlayerInputContext | undefined {
  const { state, steps } = session;
  const speaker = state.characters.find(({ id }) => id === state.awaiting?.player);
  if (speaker === undefined) {
    return undefined;
  }
  const scene = state.world.scene;
  const now = tickContext(scene, state.tick);
  const others = state.characters.filter(({ id }) => id !== speaker.id);
  const audible = hearers(scene.grid, { volume: "SHOUT", noise: now.noise }, speaker.cell, others);
  const facts = recentFacts(session, speaker, menu);
  const people = new Set([
    ...others.map(({ id }) => id),
    ...facts.flatMap((fact) => [...fact.people, ...fact.offenders]),
  ]);
  return {
    point: { generation, step: steps, player: speaker.id },
    listeners: audible.filter(({ earshot }) => earshot === "DIRECT").map(({ id }) => id),
    people: [...people].sort(compareIds),
    facts: facts.map((fact) => ({ ...fact, people: [...fact.people] })),
    phase: now.phase,
  };
}
