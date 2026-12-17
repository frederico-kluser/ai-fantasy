import { createScene } from "@ai-fantasy/engine";
import { describe, expect, it } from "vitest";

import { presets, unwrap } from "../../test/fixtures.ts";
import { createFakeSystemOne } from "../fakes.ts";
import type { PremiseDraft } from "./model.ts";
import { readPremise } from "./read.ts";

const PREMISE = {
  premise: "Num mercado chuvoso, Lia reencontra a mãe que a ensinou a ler.",
  characterLines: ["Eu sou Lia: uma jovem aprendiz", "Mara: mãe de Lia"],
  castSeed: 7,
};

function choice(option: string, confidence = 1) {
  return { type: "choice", choice: option, confidence };
}

const RECORDED_ANSWERS = {
  place: choice("market"),
  naturalTag: choice("NONE"),
  weather: choice("rain", 0.6),
  dayPhase: choice("MORNING"),
  playerPresent: { type: "noul", noul: 1 },
  "c0.archetype": choice("scholar"),
  "c0.ageBand": choice("YOUNG"),
  "c0.drive1": choice("curiosity"),
  "c0.drive2": choice("curiosity"),
  "c0.association": choice("NONE"),
  "c1.archetype": choice("caretaker"),
  "p0_1.bond": choice("parent_child.ba"),
  "p0_1.event1": choice("taught_craft"),
  "p0_1.event1By": choice("FIRST"),
  "p0_1.event2": choice("NONE"),
};

function recordedPort() {
  return createFakeSystemOne({ answers: RECORDED_ANSWERS });
}

function openedHash({
  cast,
  place,
  naturalTag,
  weather,
  startMinute,
  player,
}: PremiseDraft): string {
  const seeds = { castSeed: 7, sceneSeed: 11 };
  return unwrap(
    createScene(presets(), { cast, place, naturalTag, weather, startMinute, player, seeds }),
  ).hash;
}

describe("premise mapping (presets §10)", () => {
  it("given fake SOM answers for a premise when mapping then the draft uses the presets and marks the uncertain field", async () => {
    const port = recordedPort();

    const draft = unwrap(await readPremise(port, PREMISE, presets()));

    expect({
      draft,
      calls: port.calls.map(({ questions }) => Object.keys(questions).length),
    }).toMatchObject({
      draft: {
        place: "market",
        weather: "rain",
        naturalTag: null,
        startMinute: 540,
        player: 0,
        lowConfidence: [{ id: "weather", confidence: 6000 }],
        cast: {
          characters: [
            {
              archetype: "scholar",
              identity: { name: "Lia", ageBand: "YOUNG" },
              dominantDrives: ["curiosity"],
            },
            { archetype: "caretaker", identity: { name: "Mara" } },
          ],
        },
      },
      calls: [5, 14, 5],
    });
  });

  it("given a directional bond when mapping then A is the second character and FIRST still authored the event", async () => {
    const draft = unwrap(await readPremise(recordedPort(), PREMISE, presets()));

    expect(draft.cast.bonds).toMatchObject([
      { a: 1, b: 0, archetype: "parent_child", events: [{ event: "taught_craft", author: 0 }] },
    ]);
  });

  it("given recorded answers and the same seeds when opening twice then the draft and hash agree", async () => {
    const first = unwrap(await readPremise(recordedPort(), PREMISE, presets()));
    const second = unwrap(await readPremise(recordedPort(), PREMISE, presets()));
    expect({ draft: second, hash: openedHash(second) }).toStrictEqual({
      draft: first,
      hash: openedHash(first),
    });
  });

  it("given no lines and a count of three when mapping then defaults fill the cast with only the scene call", async () => {
    const port = createFakeSystemOne({ answers: { characterCount: choice("3") } });

    const draft = unwrap(await readPremise(port, { ...PREMISE, characterLines: [] }, presets()));

    expect({
      calls: port.calls.length,
      names: new Set(draft.cast.characters.map(({ identity }) => identity.name)).size,
      bonds: draft.cast.bonds,
    }).toEqual({ calls: 1, names: 3, bonds: [] });
  });

  it("given a place outside the offered presets when mapping then validation rejects the reading", async () => {
    const port = createFakeSystemOne({ answers: { place: choice("spaceship") } });

    const result = await readPremise(port, PREMISE, presets());

    expect(result).toMatchObject({ ok: false, error: { kind: "INVALID_ANSWERS" } });
  });
});
