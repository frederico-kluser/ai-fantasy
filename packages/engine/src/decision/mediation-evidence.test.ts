import { expect, it } from "vitest";

import { aLabel, anActFact, factIdOf, ids } from "../../test/support/acts.ts";
import { aBond, aCharacter } from "../../test/support/character.ts";
import { aDecisionScene } from "../../test/support/decision.ts";
import { toBp } from "../domain/bp.ts";
import { createCopy, type Perspective } from "../memory/copy.ts";
import { mediationContext, mediationTerm } from "./mediation-evidence.ts";

const quarrel = anActFact(0, 2, aLabel({ act: "THREATEN", targets: ids(3), tone: "AGGRESSIVE" }));
const offer = aLabel({ act: "OFFER", targets: ids(3), object: "HELP", tone: "WARM" });

function witness(perspective: Exclude<Perspective, "TOLD">, affection: number) {
  const author = aCharacter(1, 0, {
    bonds: [aBond(3, { affection })],
    memories: [createCopy(factIdOf(0), { perspective }, toBp(0))],
  });
  return aDecisionScene(author, {
    facts: [quarrel],
    others: [aCharacter(2, 1), aCharacter(3, 2)],
    tick: 8,
  });
}

it("given the same nearby confrontation when the witness only saw it then it has no verbal conflict evidence", () => {
  expect(mediationContext(witness("SEEN", 8000))).toBeNull();
  expect(mediationContext(witness("DIRECT", 8000))).toMatchObject({
    source: 2,
    recipient: 3,
    fact: 0,
  });
});

it("given the same heard confrontation when a witness has a stronger bond then support receives a larger adjustment", () => {
  const acquainted = mediationContext(witness("DIRECT", 2000));
  const close = mediationContext(witness("DIRECT", 8000));
  expect(mediationTerm(close, offer)).toBeGreaterThan(mediationTerm(acquainted, offer));
});
