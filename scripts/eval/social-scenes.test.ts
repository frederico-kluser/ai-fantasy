import { cellDistance, earshot, loadPresets, startSession } from "@ai-fantasy/engine";
import { describe, expect, it } from "vitest";

import { materializeSocialPairs } from "./social-scenes.ts";
import { valueOf } from "./run.ts";

const presets = valueOf(loadPresets(), "default presets");
const pairs = materializeSocialPairs(11, 3);

describe("autonomous scenario pairs", () => {
  it("given the social catalog when both variants open then the eight pairs have only autonomous participants", () => {
    expect(pairs.map((pair) => pair.id)).toEqual([
      "S01",
      "S02",
      "S03",
      "S04",
      "S05",
      "S06",
      "S07",
      "S08",
    ]);
    for (const { a, b } of pairs) {
      for (const scene of [a, b]) {
        const opening = valueOf(startSession(presets, scene.setup), scene.id);
        expect(opening.state.world.player).toBeNull();
        expect(opening.state.control).toBe("AUTO");
        expect(scene.script.inputs).toEqual([]);
      }
    }
  });

  it("given the secret pair when Lina moves then her whisper range changes without changing the cast", () => {
    const { a, b } = pairs[0]!;
    expect(a.setup.cast).toEqual(b.setup.cast);
    const perception = [a, b].map((scene) => {
      const { state } = valueOf(startSession(presets, scene.setup), scene.id);
      return earshot(
        state.world.scene.grid,
        { volume: "WHISPER", noise: 0 },
        state.characters[0]!.cell,
        state.characters[2]!.cell,
      );
    });
    expect(perception).toEqual(["FRAGMENT_RANGE", "DIRECT"]);
  });

  it("given the reunion pair when prepared then only the shared time changes", () => {
    const { a, b } = pairs[1]!;
    expect(a.setup).toEqual(b.setup);
    expect(a.next?.gap).toEqual({ hours: 72, together: [] });
    expect(b.next?.gap).toEqual({ hours: 72, together: [[0, 1]] });
    expect(a.next?.setup).toEqual(b.next?.setup);
    expect(b.next?.setup.player).toBeNull();
    expect(b.next?.script).toEqual({ inputs: [], autoSteps: 12 });
  });

  it("given the physical contact control when the target moves then the distances are one and two cells", () => {
    const { a, b } = pairs[7]!;
    const distances = [a, b].map((scene) => {
      const { state } = valueOf(startSession(presets, scene.setup), scene.id);
      return cellDistance(
        state.world.scene.grid,
        state.characters[0]!.cell,
        state.characters[1]!.cell,
      );
    });
    expect(distances).toEqual([1, 2]);
  });
});
