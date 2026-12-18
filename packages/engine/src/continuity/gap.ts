/** Daily changes between slices, in whole basis points (simulation-model §14). */
import { directedDeficit, withDirectedDeficit, type DirectedDeficit } from "../character/drives.ts";
import { expireCommitments } from "../character/commitments.ts";
import type { CharacterState } from "../character/state.ts";
import { toBipolarBp, toBp } from "../domain/bp.ts";
import { BP_SCALE, div, mulBp } from "../domain/math.ts";
import type { CharacterId } from "../domain/ids.ts";
import { MEMORIES_MAX } from "../domain/constants.ts";
import { fadeFactDetails, isLasting, type FactCopy } from "../memory/copy.ts";
import { TRAIT_IDS } from "../presets/traits.ts";
import { crystallize } from "../personality/crystallization.ts";
import { rememberCharacter, type CampaignCharacter } from "./character.ts";

/** A gap after its membership and hours have been validated. */
export interface Gap {
  readonly days: number;
  readonly together: readonly (readonly CharacterId[])[];
  readonly nextSlice?: number;
}

const CLOSENESS = 6000;
const LONGING_PER_DAY = 500;
const JUSTICE_DECAY = 1000;
const MEMORY_DECAY = 100;
const MEMORY_APTITUDE_DIVISOR = 200;
const DETAILS_FIDELITY_MIN = 3000;
const TENDENCY_DECAY = 1000;

/** Repeats integer decay exactly; after a zero delta further days preserve the value. */
function fade(value: number, rate: number, days: number): number {
  let remaining = value;
  for (let day = 0; day < days; day += 1) {
    const delta = mulBp(remaining, rate);
    if (delta === 0) {
      break;
    }
    remaining -= delta;
  }
  return remaining;
}

function longing(character: CharacterState, gap: Gap): readonly DirectedDeficit[] {
  const affected = character.bonds.filter(
    ({ target, axes }) =>
      Math.max(axes.closeness, axes.affection) >= CLOSENESS &&
      !gap.together.some((group) => group.includes(character.id) && group.includes(target)),
  );
  const extra = Math.min(gap.days, div(BP_SCALE, LONGING_PER_DAY)) * LONGING_PER_DAY;
  return extra === 0
    ? character.drives.directed.intimacy
    : affected.reduce<readonly DirectedDeficit[]>(
        (intimacy, { target }) =>
          withDirectedDeficit(
            intimacy,
            target,
            directedDeficit(character.drives, "intimacy", target) + extra,
          ),
        character.drives.directed.intimacy,
      );
}

function survivingMemories(character: CharacterState, days: number): FactCopy[] {
  const rate = MEMORY_DECAY - div(character.aptitudes.memory, MEMORY_APTITUDE_DIVISOR);
  return character.memories
    .filter(isLasting)
    .sort((a, b) => b.importance - a.importance || b.fact - a.fact)
    .slice(0, MEMORIES_MAX)
    .sort((a, b) => a.fact - b.fact)
    .map((copy) => {
      const fidelity = toBp(fade(copy.fidelity, rate, days));
      const surviving = days > 0 && fidelity < DETAILS_FIDELITY_MIN ? fadeFactDetails(copy) : copy;
      return { ...surviving, fidelity };
    });
}

/** Crystallizes first, then applies the interval to the persistent parts of a character. */
export function carryOver(character: CharacterState, gap: Gap): CampaignCharacter {
  const fixed = crystallize(character);
  const persistent = rememberCharacter(fixed);
  const { commitments } = persistent;
  const { drives } = fixed;
  const directed = {
    ...drives.directed,
    intimacy: longing(fixed, gap),
    justice: drives.directed.justice.map((entry) => ({
      ...entry,
      deficit: toBp(fade(entry.deficit, JUSTICE_DECAY, gap.days)),
    })),
  };
  const tendencies = { ...fixed.tendencies };
  for (const id of TRAIT_IDS) {
    tendencies[id] = toBipolarBp(fade(tendencies[id], TENDENCY_DECAY, gap.days));
  }
  return {
    ...persistent,
    drives: { ...drives, directed },
    tendencies,
    memories: survivingMemories(fixed, gap.days),
    ...(commitments === undefined
      ? {}
      : {
          commitments: expireCommitments(commitments, gap.nextSlice ?? 0),
        }),
  };
}
