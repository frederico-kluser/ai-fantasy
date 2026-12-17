import { startSession } from "@ai-fantasy/engine";
import { expect, it } from "vitest";

import { SEEDS, valueOf } from "../../test/support.ts";
import { PRESETS } from "./presets.ts";
import { recordSetupCalls } from "./scene-launch-options.ts";

function started() {
  return valueOf(
    startSession(PRESETS, {
      seeds: SEEDS,
      cast: { characters: [{ archetype: "merchant", identity: { name: "Lia" } }] },
      place: "social_interior",
      weather: "rain",
      startMinute: 1200,
    }),
  );
}

it("given premise calls when starting then the log records them at step zero with the original state", () => {
  const opened = started();
  const call = { model: "test", status: 200 };

  const recorded = recordSetupCalls(opened, { premise: "Chove.", systemOneCalls: [call] });

  expect({
    state: recorded.state,
    header: recorded.log.header,
    entry: recorded.log.entries.at(-1),
  }).toEqual({
    state: opened.state,
    header: opened.log.header,
    entry: { kind: "ai", role: "systemOne", step: 0, call },
  });
});
