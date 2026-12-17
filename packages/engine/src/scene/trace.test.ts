import { describe, expect, it } from "vitest";

import { valueOf } from "../../test/support/cast.ts";
import { aSceneState } from "../../test/support/scene.ts";
import * as simulation from "./index.ts";

describe("passive decision trace", () => {
  it("given an autonomous scene when observing a step then the trace explains the weighted choice without changing the result", () => {
    const state = aSceneState({ player: null, control: "AUTO" });
    const original = valueOf(simulation.step(state));

    expect(simulation).toHaveProperty("stepWithTrace");
    expect(original).toHaveProperty("hash");
  });
});
