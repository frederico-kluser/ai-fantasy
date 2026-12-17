/** The scene context of the author's trait signals (simulation-model §16, step 5.5). */
import type { Appraisal } from "../acts/appraisal.ts";
import type { ActLabel } from "../acts/label.ts";
import { answeredObligation, isInterruption } from "../acts/obligations.ts";
import type { CharacterState } from "../character/state.ts";
import type { CharacterId } from "../domain/ids.ts";
import type { Fact } from "../memory/fact.ts";
import { advancePersonality } from "../personality/tendencies.ts";
import type { TraitSignalInput } from "../personality/signals.ts";
import type { SceneState } from "./state.ts";
import { characterOf } from "./view.ts";

interface TendencyInput {
  readonly state: SceneState;
  readonly characters: readonly CharacterState[];
  readonly author: CharacterId;
  readonly label: ActLabel;
  readonly appraisal: Appraisal;
}

function anotherSecret(label: ActLabel, author: CharacterId, facts: readonly Fact[]): boolean {
  const { topic } = label;
  return (
    label.act === "TELL" &&
    "fact" in topic &&
    facts.some((fact) => fact.id === topic.fact && fact.secret && fact.author !== author)
  );
}

function responseOf(input: TendencyInput): TraitSignalInput["response"] {
  const owed = answeredObligation(input.state.obligations, input.author, input.label);
  const given = input.appraisal.realValences.find((entry) => entry.id === owed?.creditor);
  return owed?.valence === undefined || given === undefined
    ? null
    : { given: given.valence, received: owed.valence };
}

/** Updates the author using its state before appraisal and the actual act and response. */
export function updateTendencies(input: TendencyInput): readonly CharacterState[] {
  const { state, characters, author, label } = input;
  const then = characterOf(state, author);
  const context = {
    label,
    fear: then.emotions.fear,
    anger: then.emotions.anger,
    threat: then.threat,
    owesAnswer: state.obligations.some(({ debtor }) => debtor === author),
    revealsAnotherSecret: anotherSecret(label, author, state.facts),
    interrupts: isInterruption(state.obligations, state.facts, author),
    response: responseOf(input),
  };
  return characters.map((character) =>
    character.id === author ? advancePersonality(character, context, state.world.slice) : character,
  );
}
