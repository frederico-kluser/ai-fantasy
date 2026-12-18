import { expect, it } from "vitest";

import { aLabel, anActFact, factIdOf, ids } from "../../test/support/acts.ts";
import { aBond, aCharacter } from "../../test/support/character.ts";
import { aDecisionScene } from "../../test/support/decision.ts";
import { toBp } from "../domain/bp.ts";
import { createCopy, type Perspective } from "../memory/copy.ts";
import { generateCandidates } from "./candidates.ts";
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

it("given a recent intervention when the same conflict flares again then repeated support receives no added score", () => {
  const initial = witness("DIRECT", 8000);
  const again = { ...quarrel, id: factIdOf(2), tick: 6 };
  const author = {
    ...initial.author,
    memories: [
      ...initial.author.memories,
      createCopy(again.id, { perspective: "DIRECT" }, toBp(0)),
    ],
  };
  const alreadyTried = anActFact(1, 1, offer);
  const context = mediationContext({ ...initial, author, facts: [quarrel, alreadyTried, again] });
  expect(context?.coolingDown).toBe(true);
  expect(mediationTerm(context, offer)).toBe(0);
});

it("given a heard threat and room to intervene when generating then help and a question can compete with ordinary acts", () => {
  const scene = witness("DIRECT", 8000);
  const options = generateCandidates({ ...scene, mediation: mediationContext(scene) });
  const help = options.filter(({ label }) => label.act === "OFFER" && label.object === "HELP");
  const questions = options.filter(({ label }) => label.act === "ASK");
  expect(help.map(({ label }) => label.targets)).toContainEqual(ids(3));
  expect(questions.map(({ label }) => label.topic)).toContainEqual({ type: "EVENT", fact: 0 });
});
