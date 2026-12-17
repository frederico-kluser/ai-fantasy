import { createScene, toBp, type RenderRequested } from "@ai-fantasy/engine";
import { describe, expect, it } from "vitest";

import { charId, factId, presets, unwrap } from "../../test/fixtures.ts";
import { buildStagingPackage } from "./package.ts";

const OPENED = unwrap(
  createScene(presets(), {
    seeds: { castSeed: 11, sceneSeed: 23 },
    cast: {
      characters: [
        { archetype: "protector", identity: { name: "Lia" } },
        { archetype: "merchant", identity: { name: "Bento" } },
      ],
    },
    place: "social_interior",
    weather: "clear",
    startMinute: 1200,
  }),
);

const EVENT: RenderRequested = {
  kind: "RenderRequested",
  tick: 23,
  fact: factId(98),
  speaker: charId(0),
  listeners: [{ id: charId(1), perspective: "DIRECT" }],
  label: {
    act: "ASK",
    tone: "NEUTRAL",
    targets: [charId(1)],
    volume: "NORMAL",
    topic: { type: "SECRET", fact: factId(77) },
    isFalse: false,
    intensity: toBp(8421),
  },
  band: null,
  knownFacts: [],
};

const CONTEXT = {
  state: OPENED.state,
  event: EVENT,
  identities: OPENED.identities,
  place: "social_interior",
  premise: "Lia procura abrigo da chuva.",
  recentLines: [
    { fact: factId(77), name: "Bento", fala: "O dinheiro está na adega secreta.", gesto: "" },
  ],
  events: [],
} as const;

describe("staging with the engine's symbolic data", () => {
  it("given integer state values when staging then the model package contains words for the scene and the act", () => {
    const staged = unwrap(buildStagingPackage(CONTEXT));

    expect(staged.package.act.intensity).toBe("forte");
    expect(JSON.stringify(staged.package)).not.toMatch(/\d/u);
  });

  it("given a secret outside the speaker’s copies when staging then neither the topic nor the recent lines reveal it", () => {
    const state = {
      ...OPENED.state,
      facts: [
        {
          kind: "HISTORY",
          id: factId(77),
          author: charId(1),
          subject: charId(0),
          event: "secret_affair",
          secret: true,
          offenders: [charId(1)],
        },
      ],
    } as const;
    const staged = unwrap(buildStagingPackage({ ...CONTEXT, state }));

    expect(staged.package).toMatchObject({
      act: { topic: "um acontecimento sobre o qual pergunta" },
      knownFacts: [],
      recentLines: [],
    });
  });
});
