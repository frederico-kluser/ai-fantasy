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
