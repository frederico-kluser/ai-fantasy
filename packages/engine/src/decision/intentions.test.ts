import { expect, it } from "vitest";

import { aboutFact, aLabel, anActFact, factIdOf, ids } from "../../test/support/acts.ts";
import { aCharacter } from "../../test/support/character.ts";
import { aDecisionScene } from "../../test/support/decision.ts";
import { toBp } from "../domain/bp.ts";
import { createCopy } from "../memory/copy.ts";
import type { ActFact } from "../memory/fact.ts";
import { repairIntention } from "./intentions.ts";

const offence = {
  ...anActFact(0, 1, aLabel({ act: "TEASE", targets: ids(2), tone: "AGGRESSIVE" }), 2),
  offenders: ids(1),
};
const apology = anActFact(
  1,
  1,
  aLabel({ act: "APOLOGIZE", targets: ids(2), topic: aboutFact("EVENT", 0) }),
  4,
);
const refusal = anActFact(
  2,
  2,
  aLabel({ act: "REFUSE", targets: ids(1), topic: aboutFact("EVENT", 0) }),
  6,
);

function scene(witnessAt: number, later: readonly ActFact[] = []) {
  const facts = [offence, ...later];
  const memories = facts.map(({ id }) => createCopy(id, { perspective: "DIRECT" }, toBp(7000)));
  return aDecisionScene(aCharacter(1, 0, { memories }), {
    facts,
    others: [aCharacter(2, 1), aCharacter(3, witnessAt)],
  });
}

it("given a witness within earshot when the scene opens a private turn again then the same intention resumes", () => {
  expect(repairIntention(scene(2), 5)).toMatchObject({
    origin: factIdOf(0),
    strategy: "DEFER",
  });
  expect(repairIntention(scene(19), 7)).toMatchObject({
    origin: factIdOf(0),
    strategy: "RESUME",
  });
});

it("given a refusal answering the apology when the target is alone again then the strategy stops", () => {
  expect(repairIntention(scene(19, [apology, refusal]), 8)).toMatchObject({ strategy: "STOP" });
});

it("given an unaddressed apology when the intention reaches its deadline then it expires", () => {
  expect(repairIntention(scene(2), 900)).toBeNull();
});
