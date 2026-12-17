import { expect, it } from "vitest";

import {
  aboutFact,
  aHistoryFact,
  aLabel,
  anActFact,
  factIdOf,
  ids,
} from "../../test/support/acts.ts";
import { aCharacter } from "../../test/support/character.ts";
import { aDecisionScene } from "../../test/support/decision.ts";
import { toBp } from "../domain/bp.ts";
import { createCopy } from "../memory/copy.ts";
import type { ActFact } from "../memory/fact.ts";
import { intentionAdjustment, repairIntention } from "./intentions.ts";
import { candidateTopics } from "./topics.ts";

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
  expect(repairIntention(scene(19), 61)).toMatchObject({ strategy: "RESUME" });
  expect(repairIntention(scene(19), 62)).toBeNull();
});

it("given the recipient asks about the episode when a private turn opens then the author can clarify", () => {
  const question = anActFact(
    2,
    2,
    aLabel({ act: "ASK", targets: ids(1), topic: aboutFact("EVENT", 0) }),
    6,
  );
  const state = { ...scene(19, [apology, question]), tick: 8 };

  expect(repairIntention(state, 8)).toMatchObject({ strategy: "CLARIFY", cue: factIdOf(2) });
  expect(intentionAdjustment(state, { ...question.label, targets: ids(2) })).toBe(250);
});

it("given a private repair when the target's unobserved fear changes then the planned incentive is identical", () => {
  const base = scene(19);
  const target = aCharacter(2, 1);
  const anxious = { ...target, emotions: { ...target.emotions, fear: toBp(9000) } };
  const state = { ...base, tick: 5, others: [target, aCharacter(3, 19)] };
  const alternative = { ...state, others: [anxious, aCharacter(3, 19)] };

  expect(intentionAdjustment(state, apology.label)).toBeGreaterThan(0);
  expect(intentionAdjustment(alternative, apology.label)).toBe(
    intentionAdjustment(state, apology.label),
  );
});

it("given a heavier old offence when planning the current repair then its own episode becomes the topic", () => {
  const older = aHistoryFact(0, 1, 2, { offenders: ids(1) });
  const latest = { ...offence, id: factIdOf(1) };
  const memories = [
    createCopy(older.id, { perspective: "DIRECT" }, toBp(9000)),
    createCopy(latest.id, { perspective: "DIRECT" }, toBp(5000)),
  ];
  const target = aCharacter(2, 1);
  const state = aDecisionScene(aCharacter(1, 0, { memories }), {
    tick: 5,
    facts: [older, latest],
    others: [target],
    sliceStart: 1,
  });
  expect(candidateTopics(state, "APOLOGIZE", target)).toEqual([aboutFact("EVENT", 1)]);
});
