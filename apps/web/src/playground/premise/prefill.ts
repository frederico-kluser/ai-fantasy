import type { PremiseDraft } from "@ai-fantasy/ai";

import { initialPlayground, type CharacterForm, type PlaygroundState } from "../model.ts";

function characterOf(character: PremiseDraft["cast"]["characters"][number]): CharacterForm {
  const { identity, dominantDrives, archetype, dayState, association, locked } = character;
  return {
    ...identity,
    archetype,
    dayState,
    association,
    locked,
    drives: [dominantDrives[0] ?? null, dominantDrives[1] ?? null],
  };
}

/** Loads SOM suggestions into the editable fields of the playground. */
export function prefillPlayground(previous: PlaygroundState, draft: PremiseDraft): PlaygroundState {
  const { place, naturalTag, weather, startMinute, player, cast } = draft;
  return {
    ...initialPlayground(previous.seeds),
    place,
    grid: place,
    naturalTag,
    weather,
    startMinute,
    player,
    characters: cast.characters.map(characterOf),
    bonds: cast.bonds,
    positions: cast.characters.map(() => null),
    revision: previous.revision + 1,
  };
}
