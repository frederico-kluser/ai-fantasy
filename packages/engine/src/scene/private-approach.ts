import type { MovementOutcome } from "../acts/movement.ts";
import { bondToward } from "../character/bonds.ts";
import { sliceActs } from "../decision/facts.ts";
import { hasFactDetails } from "../memory/copy.ts";
import { privateApproachCell } from "../space/privacy.ts";
import type { SceneAct } from "./act.ts";
import type { SceneState } from "./state.ts";
import { characterOf, gridOf } from "./view.ts";

function shouldSeekPrivacy(state: SceneState, act: SceneAct): boolean {
  if (state.player?.id === act.author && state.player.control === "MANUAL") return false;
  const checks = act.label.targets === "GROUP" ? [] : act.label.targets;
  const target = checks[0];
  if (act.label.act !== "APPROACH" || target === undefined) return false;
  const speaker = characterOf(state, act.author);
  if (bondToward(speaker.bonds, target).axes.trust < 6500) return false;
  const detailed = new Set(speaker.memories.filter(hasFactDetails).map(({ fact }) => fact));
  if (!state.facts.some((fact) => fact.secret && detailed.has(fact.id))) return false;
  return !sliceActs(state.facts, state.world.sliceStart).some(
    (fact) =>
      fact.author === speaker.id &&
      fact.label.act === "APPROACH" &&
      fact.label.targets !== "GROUP" &&
      fact.label.targets.includes(target),
  );
}

/** Tries one bounded re-positioning for a trusted recipient before a normal approach. */
export function privateApproach(state: SceneState, act: SceneAct): MovementOutcome | null {
  const { targets } = act.label;
  const target = targets === "GROUP" ? undefined : targets[0];
  if (target === undefined || !shouldSeekPrivacy(state, act)) return null;
  const { cell } = characterOf(state, act.author);
  const others = state.characters.filter(({ id }) => id !== act.author);
  const destination = privateApproachCell(gridOf(state), cell, characterOf(state, target), others);
  return destination === null
    ? null
    : { kind: "GOAL", goal: { kind: "CELL", cell: destination }, destination };
}
