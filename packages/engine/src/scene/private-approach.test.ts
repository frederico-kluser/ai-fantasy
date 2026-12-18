import { expect, it } from "vitest";

import { aHistoryFact, aLabel, anActFact, factIdOf, ids } from "../../test/support/acts.ts";
import { aBond } from "../../test/support/character.ts";
import { aSceneState, withCharacter } from "../../test/support/scene.ts";
import { gridOf, idOf } from "../../test/support/space.ts";
import { toBp } from "../domain/bp.ts";
import { historyCopy } from "../memory/copy.ts";
import { privateApproach } from "./private-approach.ts";

function atQuietSide() {
  const base = aSceneState({ player: null, control: "AUTO" });
  const scene = { ...base.world.scene, grid: gridOf([".....", "....."]) };
  const world = { ...base.world, scene, sliceStart: factIdOf(1) };
  const secret = aHistoryFact(0, 0, 2, { secret: true });
  const placed = withCharacter({ ...base, world, facts: [secret] }, 0, (actor) => ({
    ...actor,
    cell: 0,
    bonds: [aBond(1, { trust: 8000 })],
    memories: [historyCopy(secret.id, toBp(6500))],
  }));
  return withCharacter(
    withCharacter(placed, 1, (actor) => ({ ...actor, cell: 3 })),
    2,
    (actor) => ({ ...actor, cell: 2 }),
  );
}

it("given a trusted listener and a known secret when approaching then the privacy attempt ends after one try", () => {
  const scene = atQuietSide();
  const act = { author: idOf(0), label: aLabel({ act: "APPROACH", targets: ids(1) }) };
  expect(privateApproach(scene, act)).toMatchObject({ kind: "GOAL", destination: 4 });
  const tried = { ...scene, facts: [...scene.facts, anActFact(1, 0, act.label)] };
  expect(privateApproach(tried, act)).toBeNull();
});
