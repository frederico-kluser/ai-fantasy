import { expect, it } from "vitest";

import { aLabel, ids } from "../../test/support/acts.ts";
import { valueOf } from "../../test/support/cast.ts";
import { aSceneState, idOf, PRESETS } from "../../test/support/scene.ts";
import { createSlice, endSlice } from "../continuity/index.ts";
import { campaignSchema } from "../continuity/schema.ts";
import { resolveSceneAct } from "./act.ts";
import { drawerAt } from "./view.ts";

it("given a promise accepted by two NPCs when reopening after three days then only the parties retain the agreement", () => {
  const state = aSceneState({
    player: null,
    control: "AUTO",
    positions: [
      { x: 3, y: 3 },
      { x: 4, y: 3 },
      { x: 6, y: 3 },
    ],
  });
  const topic = { type: "PERSON", person: idOf(1) } as const;
  const promised = valueOf(
    resolveSceneAct(drawerAt(state, state.tick), state, {
      author: idOf(0),
      label: aLabel({ act: "OFFER", object: "PROMISE", targets: ids(1), topic }),
    }),
  ).state;
  const accepted = valueOf(
    resolveSceneAct(drawerAt(promised, promised.tick), promised, {
      author: idOf(1),
      label: aLabel({ act: "ACCEPT", targets: ids(0), topic }),
      band: "ACCEPT",
    }),
  ).state;
  const campaign = valueOf(endSlice(accepted, { hours: 72, together: [] }));
  const persisted = campaignSchema.parse(JSON.parse(JSON.stringify(campaign)) as unknown);
  const next = valueOf(
    createSlice(
      PRESETS,
      persisted,
      {
        place: "social_interior",
        weather: "clear",
        startMinute: 660,
      },
      190,
    ),
  ).state;
  expect(next.characters.map(({ commitments }) => commitments?.[0]?.status)).toEqual([
    "ACTIVE",
    "ACTIVE",
    undefined,
  ]);
});
