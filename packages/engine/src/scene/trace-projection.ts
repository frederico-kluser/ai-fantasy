/** An observer's own decision trace and sensations, without the global act label. */
import type { CharacterId } from "../domain/ids.ts";
import type { ActListener, ActResolved } from "./events.ts";
import type { ChoiceTrace, ObservedStep, TurnTrace } from "./trace.ts";

/** The signal from a resolved act that reached this character. */
export interface ObservedAct extends ActListener {
  readonly fact: ActResolved["fact"];
  readonly tick: number;
}

/** A projection that omits all other characters' motives and hidden choices. */
export interface PerspectiveTrace {
  readonly tick: number;
  readonly turn: TurnTrace | null;
  readonly choice: ChoiceTrace | null;
  readonly perceived: readonly ObservedAct[];
}

/** Restricts a diagnostic to the given NPC's own decision and event perceptions. */
export function traceFor(observed: ObservedStep, observer: CharacterId): PerspectiveTrace {
  const { result, trace } = observed;
  const perceived = result.events.flatMap((event) => {
    if (event.kind !== "ActResolved") {
      return [];
    }
    const listener = event.listeners.find(({ id }) => id === observer);
    return listener === undefined ? [] : [{ ...listener, fact: event.fact, tick: event.tick }];
  });
  return {
    tick: trace.tick,
    turn: trace.turn.find(({ character }) => character === observer) ?? null,
    choice: trace.choice?.actor === observer ? trace.choice : null,
    perceived,
  };
}
