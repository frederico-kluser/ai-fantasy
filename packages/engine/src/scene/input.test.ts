import { describe, expect, it } from "vitest";

import { engineInputSchema } from "./input.ts";

const CHAT = {
  act: "CHAT",
  tone: "WARM",
  targets: [1],
  topic: { type: "SMALL_TALK" },
  intensity: 5000,
  volume: "NORMAL",
  isFalse: false,
};

describe("engineInputSchema (overview §3.2, invariant 10)", () => {
  it("given a well-formed player act from outside when reading it then it becomes an input", () => {
    const parsed = engineInputSchema.safeParse({ kind: "PLAYER_ACT", act: CHAT });

    expect(parsed).toStrictEqual({ success: true, data: { kind: "PLAYER_ACT", act: CHAT } });
  });

  it.each([
    ["an act out of the catalog", { kind: "PLAYER_ACT", act: { ...CHAT, act: "DANCE" } }],
    ["a fractional intensity", { kind: "PLAYER_ACT", act: { ...CHAT, intensity: 0.5 } }],
    ["a field the label does not have", { kind: "PLAYER_ACT", act: { ...CHAT, text: "Olá" } }],
    ["a negative character id", { kind: "TAKE_TURN", characterId: -1 }],
    ["an unknown kind", { kind: "SET_MOOD", mood: "HAPPY" }],
  ])("given %s when reading the input then it is refused", (_case, raw) => {
    expect(engineInputSchema.safeParse(raw).success).toBe(false);
  });
});
