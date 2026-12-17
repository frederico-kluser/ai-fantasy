/**
 * The tendencies of who acted (simulation-model §13, §16 sub-step 5.5). The
 * scene step calls this after recording each act; it changes nothing until
 * SOC-06 brings the trait signals of each act and tone.
 */
import type { ActLabel } from "../acts/label.ts";
import type { CharacterState } from "../character/state.ts";
import type { CharacterId } from "../domain/ids.ts";

/** An act whose author's tendencies may move. */
export interface TendencyInput {
  /** The characters present after the act was recorded. */
  readonly characters: readonly CharacterState[];
  readonly author: CharacterId;
  readonly label: ActLabel;
}

/** The characters after the tendencies of the author moved (none yet: SOC-06). */
export function updateTendencies(input: TendencyInput): readonly CharacterState[] {
  return input.characters;
}
