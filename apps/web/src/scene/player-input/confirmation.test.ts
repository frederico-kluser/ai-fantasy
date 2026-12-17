import { toBp } from "@ai-fantasy/engine";
import { expect, it } from "vitest";

import { directCandidate } from "../../engine/player-line-protocol.ts";

it("given 6500 bp when reading a complete candidate then the player must confirm it", () => {
  const candidate = directCandidate({
    act: "GREET",
    candidate: {
      act: "GREET",
      tone: "WARM",
      targets: "GROUP",
      topic: { type: "SMALL_TALK" },
      intensity: toBp(3000),
      volume: "NORMAL",
      isFalse: false,
    },
    confidence: 6500,
    needsConfirmation: false,
    gaps: [],
    answers: {},
  });

  expect(candidate).toBeNull();
});
