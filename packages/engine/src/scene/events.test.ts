import { expect, it } from "vitest";

import { aHistoryFact, factIdOf, ids } from "../../test/support/acts.ts";
import { aCharacter } from "../../test/support/character.ts";
import { toBp } from "../domain/bp.ts";
import { createCopy } from "../memory/copy.ts";
import { knownFactsOf } from "./events.ts";

it("given the same fragment when the hidden offender changes then the published perspective stays identical", () => {
  const fragment = createCopy(factIdOf(0), { perspective: "FRAGMENT" }, toBp(7500));
  const speaker = aCharacter(1, 0, { memories: [fragment] });
  const a = aHistoryFact(0, 2, 1, { offenders: ids(2) });
  const b = aHistoryFact(0, 2, 1, { offenders: ids(3) });
  expect(knownFactsOf(speaker, [a], factIdOf(1))).toEqual(knownFactsOf(speaker, [b], factIdOf(1)));
});

function speakerWithMemories() {
  const facts = Array.from({ length: 14 }, (_, id) => aHistoryFact(id, 2, 1));
  const ordinary = facts
    .slice(1, 13)
    .map(({ id }) => createCopy(id, { perspective: "DIRECT" }, toBp(5000)));
  const original = createCopy(factIdOf(0), { perspective: "DIRECT" }, toBp(10));
  const memories = [original, ...ordinary];
  return { facts, speaker: aCharacter(1, 0, { memories }) };
}

it("given twelve stronger memories when speaking of a known episode then it takes one of the twelve places", () => {
  const { facts, speaker } = speakerWithMemories();
  const views = (referenced: number) =>
    knownFactsOf(speaker, facts, factIdOf(14), factIdOf(referenced)).map(({ fact }) => fact);

  expect(views(0)).toEqual([0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
  expect(views(13)).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
});
