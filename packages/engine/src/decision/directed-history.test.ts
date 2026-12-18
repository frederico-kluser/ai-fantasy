import { expect, it } from "vitest";

import { aLabel, anActFact, ids } from "../../test/support/acts.ts";
import { aCharacter } from "../../test/support/character.ts";
import { aDecisionScene } from "../../test/support/decision.ts";
import { idOf } from "../../test/support/space.ts";
import { toBp } from "../domain/bp.ts";
import { createCopy } from "../memory/copy.ts";
import { directedHistory } from "./directed-history.ts";

it("given a past offence when only one person knows the episode then only that observer has adverse evidence", () => {
  const offence = {
    ...anActFact(0, 2, aLabel({ act: "THREATEN", targets: ids(3) })),
    offenders: ids(2),
  };
  const known = createCopy(offence.id, { perspective: "DIRECT" }, toBp(6800));
  const options = { facts: [offence], others: [aCharacter(2, 1), aCharacter(3, 2)] };
  const aware = aDecisionScene(aCharacter(1, 0, { memories: [known] }), options);
  const absent = aDecisionScene(aCharacter(1, 0), options);
  expect(directedHistory(aware).find(({ target }) => target === idOf(2))?.reputation).toBeLessThan(
    0,
  );
  expect(directedHistory(absent).find(({ target }) => target === idOf(2))?.reputation ?? 0).toBe(0);
});

it("given refusals and later cooperation from one partner when learning then the other partner stays neutral", () => {
  const facts = [
    ...[0, 1].map((n) => ({
      ...anActFact(n, 2, aLabel({ act: "REFUSE", targets: ids(1) })),
      band: "REFUSE" as const,
    })),
    ...[2, 3, 4].map((n) => ({
      ...anActFact(n, 2, aLabel({ act: "ACCEPT", targets: ids(1) })),
      band: "ACCEPT" as const,
    })),
  ];
  const maker = (count: number) => {
    const heard = facts.slice(0, count);
    const memories = heard.map(({ id }) => createCopy(id, { perspective: "DIRECT" }, toBp(6800)));
    return aDecisionScene(aCharacter(1, 0, { memories }), {
      facts: heard,
      others: [aCharacter(2, 1), aCharacter(3, 2)],
    });
  };
  const before = directedHistory(maker(2));
  const after = directedHistory(maker(5));
  expect(before.find(({ target }) => target === idOf(2))?.cooperation).toBeLessThan(0);
  expect(after.find(({ target }) => target === idOf(2))?.cooperation).toBeGreaterThan(0);
  expect(after.find(({ target }) => target === idOf(3))?.cooperation ?? 0).toBe(0);
});
