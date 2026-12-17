/** The actor's own status and its perception of the people involved. */
import {
  bondToward,
  effectiveTrait,
  type AgeBand,
  type CharacterId,
  type CharacterIdentity,
  type CharacterState,
  type Presets,
  type SpeechRegister,
} from "@ai-fantasy/engine";

import type { StagingPackage } from "./schema.ts";
import { inWords, nameOf, strongest } from "./words.ts";

/** Character presentation is kept outside the engine state. */
export type PersonName = (id: CharacterId) => string;

const AGES: Readonly<Record<AgeBand, string>> = {
  CHILD: "criança",
  TEEN: "adolescente",
  YOUNG: "jovem",
  ADULT: "adulto",
  ELDER: "idoso",
};
const REGISTERS: Readonly<Record<SpeechRegister, string>> = {
  FORMAL: "formal",
  COLLOQUIAL: "coloquial",
  RUSTIC: "rústico",
  CULTURED: "culto",
  ARCHAIC: "arcaico",
};
const DISTINCTIVE_TRAIT = 5000;
const SALIENT_BOND = 3000;

/** The names of the cast, including people outside the scene. */
export function peopleOf(identities: readonly CharacterIdentity[]): PersonName {
  return (id) => identities.find((person) => person.id === id)?.name.trim() || "personagem";
}

function thermalName(value: number): string {
  return value < 0 ? "frio" : "calor";
}

/** The original actor, in words, without the state numbers or internal labels. */
export function speakerInWords(
  character: CharacterState,
  identity: CharacterIdentity | undefined,
  presets: Presets,
  signals: string[],
): StagingPackage["speaker"] {
  const traits = presets.traits.map(({ id, negativePole, positivePole }) => {
    const value = effectiveTrait(character.traits, character.tendencies, id);
    return { name: value < 0 ? negativePole : positivePole, value };
  });
  const emotions = presets.emotions.map(({ id, name }) => ({
    name,
    value: character.emotions[id],
  }));
  const needs = presets.bodyNeeds.map(({ id, name }) => ({
    name: id === "thermal" ? thermalName(character.body.thermal) : name,
    value: character.body[id],
  }));
  return {
    name: identity?.name.trim() || "personagem",
    age: AGES[identity?.ageBand ?? "ADULT"],
    register: REGISTERS[identity?.speechRegister ?? "COLLOQUIAL"],
    archetype: nameOf(
      presets.characterArchetypes,
      identity?.archetype ?? "",
      "sem arquétipo específico",
    ),
    traits: strongest(traits, DISTINCTIVE_TRAIT).map(({ name }) => name),
    emotions: strongest(emotions).map(inWords),
    needs: strongest(needs).map(inWords),
    signals,
  };
}

function impressionOf(
  character: CharacterState,
  listener: CharacterId,
  presets: Presets,
): string[] {
  const impression = character.perceptions.find(({ target }) => target === listener);
  if (impression === undefined) {
    return [];
  }
  const emotion = impression.apparentEmotion;
  const readings = [
    { name: "ameaça percebida", value: impression.perceivedThreat },
    { name: "hostilidade percebida", value: impression.perceivedHostility },
    { name: "interesse percebido", value: impression.perceivedInterest },
    { name: "sinceridade percebida", value: impression.perceivedSincerity },
  ];
  if (emotion !== null) {
    readings.push({
      name: nameOf(presets.emotions, emotion.emotion, "emoção aparente"),
      value: emotion.intensity,
    });
  }
  return strongest(readings).map(inWords);
}

/** A listener from the speaker's own perspective, using observed signals and directed bonds. */
export function listenerInWords(
  character: CharacterState,
  listener: CharacterId,
  name: string,
  presets: Presets,
): StagingPackage["listeners"][number] {
  const { axes, labels } = bondToward(character.bonds, listener);
  const values = presets.bondAxes.map(({ id, name: axis }) => ({ name: axis, value: axes[id] }));
  const relational = labels.map((label) => nameOf(presets.bondLabels, label, ""));
  return {
    name,
    bond: [...relational.filter(Boolean), ...strongest(values, SALIENT_BOND).map(inWords)],
    impression: impressionOf(character, listener, presets),
  };
}
