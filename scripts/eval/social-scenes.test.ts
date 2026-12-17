import assert from "node:assert/strict";

import { cellDistance, earshot, loadPresets, startSession } from "@ai-fantasy/engine";
import { describe, expect, it } from "vitest";

import { valueOf } from "./run.ts";
import { type GoldenScene } from "./scenes.ts";
import { materializeSocialPairs } from "./social-scenes.ts";

const presets = valueOf(loadPresets(), "default presets");
const pairs = materializeSocialPairs(11, 3);

function required<T>(value: T | undefined): T {
  assert(value !== undefined, "missing social scene data");
  return value;
}

function opened(scene: GoldenScene) {
  return valueOf(startSession(presets, scene.setup), scene.id).state;
}

function autonomousIds() {
  return pairs
    .filter(({ a, b }) =>
      [a, b].every((scene) => {
        const state = opened(scene);
        return (
          state.world.player === null &&
          state.control === "AUTO" &&
          scene.script.inputs.length === 0
        );
      }),
    )
    .map(({ id }) => id);
}

function linaWhisper(scene: GoldenScene) {
  const state = opened(scene);
  return earshot(
    state.world.scene.grid,
    { volume: "WHISPER", noise: 0 },
    required(state.characters[0]).cell,
    required(state.characters[2]).cell,
  );
}

function physicalDistance(scene: GoldenScene) {
  const state = opened(scene);
  return cellDistance(
    state.world.scene.grid,
    required(state.characters[0]).cell,
    required(state.characters[1]).cell,
  );
}

describe("autonomous scenario pairs", () => {
  it("given the social catalog when both variants open then all eight pairs are autonomous", () => {
    expect(autonomousIds()).toEqual(["S01", "S02", "S03", "S04", "S05", "S06", "S07", "S08"]);
  });

  it("given the secret pair when Lina moves then her whisper range changes", () => {
    const { a, b } = required(pairs[0]);
    expect([linaWhisper(a), linaWhisper(b)]).toEqual(["FRAGMENT_RANGE", "DIRECT"]);
  });

  it("given the reunion pair when prepared then only the shared time changes", () => {
    const { a, b } = required(pairs[1]);
    expect({ opening: b.setup, next: b.next }).toEqual({
      opening: a.setup,
      next: { ...a.next, gap: { hours: 72, together: [[0, 1]] } },
    });
  });

  it("given the contact control when the target moves then the distances are one and two cells", () => {
    const { a, b } = required(pairs[7]);
    expect([physicalDistance(a), physicalDistance(b)]).toEqual([1, 2]);
  });
});
