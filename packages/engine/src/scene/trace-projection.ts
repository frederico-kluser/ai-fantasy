/** An observer's own decision trace and sensations, without the global act label. */
import type { CharacterId, FactId } from "../domain/ids.ts";
import type { Belief } from "../memory/beliefs.ts";
import type { ActListener, ActResolved } from "./events.ts";
import type { ChoiceTrace, ObservedStep, TurnTrace } from "./trace.ts";

/** The signal from a resolved act that reached this character. */
export interface ObservedAct extends ActListener {
  readonly fact: ActResolved["fact"];
  readonly tick: number;
  readonly report?: {
    readonly episode: FactId;
    readonly standing: Belief["standing"];
    readonly heardAt: readonly FactId[];
  };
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
    if (listener === undefined) return [];
    const report = reportIn(observed, observer, event);
    return [{ ...listener, fact: event.fact, tick: event.tick, ...report }];
  });
  return {
    tick: trace.tick,
    turn: trace.turn.find(({ character }) => character === observer) ?? null,
    choice: trace.choice?.actor === observer ? trace.choice : null,
    perceived,
  };
}

/** Exposes retained evidence references without disclosing the technical lineage. */
function reportIn(observed: ObservedStep, observer: CharacterId, event: ActResolved) {
  const { act, topic } = event.label;
  if (act !== "TELL" || !("fact" in topic)) return {};
  const belief = observed.result.state.characters
    .find(({ id }) => id === observer)
    ?.memories.find(({ fact }) => fact === topic.fact)?.belief;
  const heardAt = belief?.evidence.map((claim) => claim.heardAt).sort((a, b) => a - b);
  if (belief === undefined || heardAt?.includes(event.fact) !== true) return {};
  return { report: { episode: topic.fact, standing: belief.standing, heardAt } };
}
