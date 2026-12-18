import { expect, it } from "vitest";

import { aDrawer, aLabel, anActFact, factIdOf, forcing, ids } from "../../test/support/acts.ts";
import { aBond, aCharacter } from "../../test/support/character.ts";
import { gridOf, idOf } from "../../test/support/space.ts";
import { toBp } from "../domain/bp.ts";
import { createCopy } from "../memory/copy.ts";
import { attentionFor, type AttentionContext } from "./attention.ts";
import { perceiveAct } from "./perspectives.ts";

const listener = aCharacter(2, 2, {
  memories: [createCopy(factIdOf(0), { perspective: "DIRECT" }, toBp(0))],
});
const partner = aCharacter(3, 3);
const voice = aLabel({ act: "CHAT", targets: ids(4) });
const context: AttentionContext = {
  tick: 8,
  sliceStart: 0,
  facts: [anActFact(0, 3, aLabel({ act: "ASK", targets: ids(2) }))],
  characters: [aCharacter(1, 1), listener, partner, aCharacter(4, 4)],
};

it("given a nearby conversation when a different voice speaks then the active partner holds the listener's attention", () => {
  expect(attentionFor(context, idOf(1), voice, listener)).toEqual({
    reason: "OTHER_PARTNER",
    partner: idOf(3),
  });
});

it("given a competing conversation when a familiar voice or a public signal calls then the listener can follow it", () => {
  const familiar = { ...listener, bonds: [aBond(1, { affection: 7000 })] };
  expect(attentionFor(context, idOf(1), voice, familiar).reason).toBe("FAMILIAR");
  expect(attentionFor(context, idOf(1), { ...voice, volume: "SHOUT" }, listener).reason).toBe(
    "LOUD",
  );
});

it("given a previous partner when they leave then their presence no longer holds attention", () => {
  const dispersed = { ...context, characters: [aCharacter(1, 1), listener] };
  expect(attentionFor(dispersed, idOf(1), voice, listener)).toEqual({
    reason: "OPEN",
    partner: null,
  });
});

it("given a second pair inside acoustic range when a listener follows its own partner then the other talk reaches it as a fragment", () => {
  const speaker = { id: idOf(1), cell: 0 };
  const heard = perceiveAct(aDrawer([forcing("HEAR_FRAGMENT", 1, 2)]), {
    grid: gridOf(["....."]),
    now: { noise: toBp(0), vision: 8 },
    author: speaker,
    label: voice,
    speech: true,
    others: [listener],
    attention: () => attentionFor(context, speaker.id, voice, listener),
  });
  expect(heard).toEqual([
    {
      id: idOf(2),
      perspective: "FRAGMENT",
      attention: { reason: "OTHER_PARTNER", partner: idOf(3) },
    },
  ]);
});

it("given an addressed listener when noise limits acoustic reach then attention cannot restore lost speech", () => {
  const input = {
    grid: gridOf(["......."]),
    now: { noise: toBp(0), vision: 8 },
    author: { id: idOf(1), cell: 0 },
    label: aLabel({ act: "CHAT", targets: ids(2) }),
    speech: true,
    others: [{ ...listener, cell: 5 }],
    attention: () => attentionFor(context, idOf(1), aLabel({ targets: ids(2) }), listener),
  };
  expect(perceiveAct(aDrawer(), input)[0]?.perspective).toBe("DIRECT");
  expect(
    perceiveAct(aDrawer([forcing("HEAR_FRAGMENT", 1, 2)]), {
      ...input,
      now: { ...input.now, noise: toBp(10000) },
    })[0]?.perspective,
  ).toBe("FRAGMENT");
});
