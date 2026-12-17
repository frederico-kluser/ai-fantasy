/** The author's recent tendencies, updated at step 5.5 (simulation-model §13 and §16). */
import type { CharacterState } from "../character/state.ts";
import { toBipolarBp } from "../domain/bp.ts";
import { TENDENCY_RATE } from "../domain/constants.ts";
import { approach } from "../domain/math.ts";
import { TRAIT_IDS, type TraitId } from "../presets/traits.ts";
import { trackTrait, type TraitEvidence } from "./crystallization.ts";
import { traitSignals, type TraitSignalInput } from "./signals.ts";

/** Moves each signaled tendency and tracks crystallization for every trait. */
export function advancePersonality(
  character: CharacterState,
  input: TraitSignalInput,
  slice: number,
): CharacterState {
  const signals = traitSignals(input);
  const tendencies = { ...character.tendencies };
  const crystallization: Partial<Record<TraitId, TraitEvidence>> = {};
  for (const id of TRAIT_IDS) {
    const before = tendencies[id];
    const signal = signals[id];
    const after =
      signal === undefined ? before : toBipolarBp(approach(before, signal, TENDENCY_RATE));
    const evidence = trackTrait(character.crystallization?.[id], before, after, slice);
    tendencies[id] = after;
    if (evidence !== undefined) {
      crystallization[id] = evidence;
    }
  }
  return { ...character, tendencies, crystallization };
}
