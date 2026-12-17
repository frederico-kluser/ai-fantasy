/** A persistent pattern becomes a fixed trait at the close of a slice (simulation-model §13). */
import { refreshBaselines, type CharacterState } from "../character/state.ts";
import { toBipolarBp } from "../domain/bp.ts";
import {
  CRYSTAL_ACTS,
  CRYSTAL_SLICES,
  CRYSTAL_STEP,
  CRYSTAL_THRESHOLD,
} from "../domain/constants.ts";
import { TRAIT_IDS, type TraitId } from "../presets/traits.ts";

/** Evidence accumulated for a trait, with distinct slice numbers in increasing order. */
export interface TraitEvidence {
  readonly acts: number;
  readonly slices: readonly number[];
}

/** Absent entries have no current pattern. */
export type Crystallization = Readonly<Partial<Record<TraitId, TraitEvidence>>>;

/** Tracks a single act's contribution to the current pattern. */
export function trackTrait(
  evidence: TraitEvidence | undefined,
  before: number,
  after: number,
  slice: number,
): TraitEvidence | undefined {
  if (Math.abs(after) < CRYSTAL_THRESHOLD || Math.sign(before) !== Math.sign(after)) {
    return undefined;
  }
  const slices = evidence?.slices ?? [];
  return {
    acts: (evidence?.acts ?? 0) + 1,
    slices: slices.at(-1) === slice ? slices : [...slices, slice],
  };
}

function ready(evidence: TraitEvidence | undefined): boolean {
  return (
    evidence !== undefined &&
    evidence.acts >= CRYSTAL_ACTS &&
    evidence.slices.length >= CRYSTAL_SLICES
  );
}

/** Crystallizes sustained tendencies and recalculates the emotion baselines. */
export function crystallize(character: CharacterState): CharacterState {
  const current = character.crystallization;
  if (current === undefined) {
    return character;
  }
  const traits = { ...character.traits };
  const crystallization: Partial<Record<TraitId, TraitEvidence>> = {};
  for (const id of TRAIT_IDS) {
    const evidence = current[id];
    if (evidence === undefined) {
      continue;
    }
    if (ready(evidence)) {
      const direction = Math.sign(character.tendencies[id]);
      traits[id] = toBipolarBp(traits[id] + direction * CRYSTAL_STEP);
    } else {
      crystallization[id] = evidence;
    }
  }
  return refreshBaselines({ ...character, traits, crystallization });
}
