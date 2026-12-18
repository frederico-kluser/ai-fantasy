import { expect, it } from "vitest";

import { aLabel, anActFact, factIdOf, ids } from "../../test/support/acts.ts";
import { aBody, aCharacter, someEmotions } from "../../test/support/character.ts";
import { aCandidate, aDecisionScene } from "../../test/support/decision.ts";
import { gridOf } from "../../test/support/space.ts";
import { toBp } from "../domain/bp.ts";
import { createCopy } from "../memory/copy.ts";
import { concealmentControl } from "../signals/emission.ts";
import { moveTick } from "../space/movement.ts";
import { pressureOf } from "./social-pressure.ts";

it("given a bodily urgency when deciding then an owed answer gains ground over a new subject", () => {
  const subject = aCandidate({ act: "CHAT", targets: ids(2) });
  const answer = aCandidate({ act: "REFUSE", targets: ids(2) }, true);
  const a = aDecisionScene(aCharacter(1, 0, { body: aBody({ bladder: 4000 }) }));
  const b = aDecisionScene(aCharacter(1, 0, { body: aBody({ bladder: 8200 }) }));

  expect(pressureOf(a, subject)).toMatchObject({ band: "NONE", physical: 0 });
  expect(pressureOf(b, subject).physical).toBeLessThan(0);
  expect(pressureOf(b, answer).physical).toBeGreaterThan(0);
});

it("given an observed threat when reacting then the adjustment follows the speaker and fades", () => {
  const threat = anActFact(0, 2, aLabel({ act: "THREATEN", targets: ids(1) }), 1);
  const self = aCharacter(1, 0, {
    emotions: someEmotions({ surprise: 8000 }),
    memories: [createCopy(factIdOf(0), { perspective: "DIRECT" }, toBp(7000))],
  });
  const scene = aDecisionScene(self, {
    tick: 2,
    facts: [threat],
    others: [aCharacter(2, 1), aCharacter(3, 2)],
  });
  const speaker = aCandidate({ act: "CHAT", targets: ids(2) });
  const other = aCandidate({ act: "CHAT", targets: ids(3) });

  expect(pressureOf(scene, speaker)).toMatchObject({ episode: factIdOf(0) });
  expect(pressureOf(scene, speaker).emotion).toBeLessThan(0);
  expect(pressureOf(scene, other).emotion).toBe(0);
  expect(pressureOf({ ...scene, tick: 20 }, speaker).emotion).toBe(0);
});

it("given the same self-control when a need becomes urgent then available concealment decreases", () => {
  expect(concealmentControl(7000, aBody({ bladder: 4000 }))).toBe(7000);
  expect(concealmentControl(7000, aBody({ bladder: 8500 }))).toBeLessThan(7000);
});

it("given an exit goal when the next cell is occupied then the character remains on its cell", () => {
  const grid = gridOf(["..."], { exits: [2] });
  const leaving = {
    id: aCharacter(1, 0).id,
    cell: 0,
    progress: 0,
    goal: { kind: "EXIT" },
  } as const;
  const blocking = { id: aCharacter(2, 1).id, cell: 1, progress: 0 };

  expect(moveTick(grid, [leaving, blocking])[0]).toEqual(leaving);
  expect(moveTick(grid, [leaving])[0]?.cell).toBe(1);
});
