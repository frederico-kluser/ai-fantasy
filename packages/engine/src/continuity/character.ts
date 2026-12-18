/** The enduring part of a character (simulation-model §14). */
import { emotionBaselines } from "../character/emotions.ts";
import type { CharacterState } from "../character/state.ts";
import { toBipolarBp, toBp } from "../domain/bp.ts";
import type { Crystallization } from "../personality/crystallization.ts";

/** The character carried across slices, with its stable id and acquired history. */
export interface CampaignCharacter extends Pick<
  CharacterState,
  | "id"
  | "traits"
  | "tendencies"
  | "aptitudes"
  | "baselineShifts"
  | "drives"
  | "bonds"
  | "associations"
  | "memories"
  | "commitments"
  | "historyApplied"
> {
  readonly crystallization: Crystallization;
}

/** Extracts what can survive a slice, also used to freeze a departing character. */
export function rememberCharacter(character: CharacterState): CampaignCharacter {
  const {
    id,
    traits,
    tendencies,
    aptitudes,
    baselineShifts,
    drives,
    bonds,
    associations,
    memories,
    commitments,
    historyApplied,
  } = character;
  return {
    id,
    traits,
    tendencies,
    aptitudes,
    baselineShifts,
    drives,
    bonds,
    associations,
    memories,
    ...(commitments === undefined ? {} : { commitments }),
    historyApplied,
    crystallization: character.crystallization ?? {},
  };
}

const ZERO = toBp(0);

/** Restores the baselines and defaults before the opening draws the body and the cell. */
export function restoreCharacter(character: CampaignCharacter): CharacterState {
  const baselines = emotionBaselines(character.traits, character.baselineShifts);
  return {
    ...character,
    cell: 0,
    baselines,
    emotions: baselines,
    body: {
      fatigue: ZERO,
      hunger: ZERO,
      thirst: ZERO,
      bladder: ZERO,
      pain: ZERO,
      intoxication: ZERO,
      thermal: toBipolarBp(0),
    },
    perceptions: [],
    threat: ZERO,
  };
}
