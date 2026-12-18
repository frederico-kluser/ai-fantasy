import { expect, it } from "vitest";

import { aLabel, anActFact, factIdOf, ids } from "../../test/support/acts.ts";
import { aBond, aCharacter, aPerception } from "../../test/support/character.ts";
import { toBp } from "../domain/bp.ts";
import { createCopy } from "../memory/copy.ts";
import { speakingOpportunity } from "./opportunity.ts";

const ask = anActFact(0, 2, aLabel({ act: "ASK", targets: ids(3) }), 2);
const limits = { tick: 5, sliceStart: 0, silentTicks: 4, facts: [ask] };
const speaker = aCharacter(1, 0, {
  bonds: [aBond(2, { dependence: 6000 }, ["BOSS"])],
  perceptions: [aPerception(2, { perceivedThreat: 7500 })],
  memories: [createCopy(factIdOf(0), { perspective: "DIRECT" }, toBp(5000))],
});

it("given an observed public question when the listener recognizes a nearby superior then the invitation and inhibition are reported separately", () => {
  const exposed = speakingOpportunity(speaker, { ...limits, perceived: ids(2, 3) });
  const outOfView = speakingOpportunity(speaker, { ...limits, perceived: ids(3) });

  expect(exposed.opening).toBeGreaterThan(0);
  expect(exposed.pause).toBeGreaterThan(0);
  expect(exposed.hierarchy).toBeLessThan(outOfView.hierarchy);
  expect(exposed.risk).toBeLessThan(outOfView.risk);
});

it("given an observer saw only the speaker when computing the opening then the inaccessible question has no effect", () => {
  const fragment = aCharacter(1, 0, {
    memories: [createCopy(factIdOf(0), { perspective: "FRAGMENT" }, toBp(5000))],
  });
  const hidden = anActFact(0, 2, aLabel({ act: "THREATEN", targets: ids(3) }), 2);

  expect(speakingOpportunity(fragment, { ...limits, perceived: ids(2, 3) })).toEqual(
    speakingOpportunity(fragment, { ...limits, facts: [hidden], perceived: ids(2, 3) }),
  );
});
