import { describe, expect, it } from "vitest";

import { aLabel } from "../../test/support/acts.ts";
import { aCharacter, someTraits } from "../../test/support/character.ts";
import type { CharacterState } from "../character/state.ts";
import { crystallize } from "./crystallization.ts";
import type { TraitSignalInput } from "./signals.ts";
import { advancePersonality } from "./tendencies.ts";

const THREAT: TraitSignalInput = {
  label: aLabel({ act: "THREATEN", tone: "AGGRESSIVE" }),
  fear: 0,
  anger: 0,
  threat: 0,
  owesAnswer: false,
  revealsAnotherSecret: false,
  interrupts: false,
  response: null,
};

function threaten(character: CharacterState, count: number, slice: number): CharacterState {
  return Array.from({ length: count }).reduce<CharacterState>(
    (current) => advancePersonality(current, THREAT, slice),
    character,
  );
}

describe("personality (simulation-model §13)", () => {
  it("given ten aggressive threats when updating then temper approaches 10000 by ten percent per act", () => {
    expect(threaten(aCharacter(0, 0), 10, 0).tendencies.temper).toBe(6511);
  });

  it("given a sustained strong tendency across two slices when crystallizing then temper moves 500", () => {
    const initial = aCharacter(0, 0, { tendencies: someTraits({ temper: 7000 }) });
    const first = crystallize(threaten(initial, 30, 0));
    const second = crystallize(threaten(first, 1, 1));

    expect([first.traits.temper, second.traits.temper]).toStrictEqual([0, 500]);
  });

  it("given a calm reply to hostility at anger 7000 when updating then self control receives a strong signal", () => {
    const input = {
      ...THREAT,
      label: aLabel({ act: "REFUSE", tone: "NEUTRAL" }),
      anger: 7000,
      response: { given: 0, received: -2 },
    };
    expect(advancePersonality(aCharacter(0, 0), input, 0).tendencies.selfControl).toBe(1000);
  });
});
