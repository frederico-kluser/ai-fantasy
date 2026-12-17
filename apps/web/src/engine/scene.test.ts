import { readyText, textRenderRequestSchema, type TextRenderRecord } from "@ai-fantasy/ai";
import { toBp, toCharacterId } from "@ai-fantasy/engine";
import { describe, expect, it } from "vitest";

import { aSetup, errorOf, inProcessEngine, valueOf } from "../../test/support.ts";

const ANA = valueOf(toCharacterId(0));
const ABSENT = valueOf(toCharacterId(7));
const BRUNO = valueOf(toCharacterId(1));
const TAKE_TURN = { kind: "TAKE_TURN", characterId: ANA } as const;

describe("scene in the engine worker", () => {
  it("given a confirmed setup when starting then the worker opens the same chosen cells", async () => {
    const engine = inProcessEngine();
    const setup = aSetup({
      positions: [
        { x: 1, y: 1 },
        { x: 2, y: 1 },
      ],
    });

    const opened = valueOf(await engine.startScene(setup));

    expect(opened.view.characters).toStrictEqual([
      { id: 0, cell: 17 },
      { id: 1, cell: 18 },
    ]);
  });

  it("given a manual player taking the turn when stepping then the worker waits at the same tick", async () => {
    const engine = inProcessEngine();
    await engine.startScene(aSetup());

    const waiting = valueOf(await engine.stepScene(TAKE_TURN));

    expect([waiting.view.tick, waiting.view.player?.awaiting, waiting.events]).toStrictEqual([
      0,
      true,
      [],
    ]);
  });

  it("given an act the engine refuses when submitting then the same player can keep deciding", async () => {
    const engine = inProcessEngine();
    await engine.startScene(aSetup());
    const waiting = valueOf(await engine.stepScene(TAKE_TURN));

    const rejected = errorOf(
      await engine.stepScene({
        kind: "PLAYER_ACT",
        act: {
          act: "GREET",
          tone: "NEUTRAL",
          targets: [ABSENT],
          topic: { type: "SMALL_TALK" },
          intensity: toBp(3000),
          volume: "NORMAL",
          isFalse: false,
        },
      }),
    );
    const after = valueOf(await engine.stepScene(null));

    expect([rejected.code, after.view.hash, after.view.player?.awaiting]).toStrictEqual([
      "STEP_REJECTED",
      waiting.view.hash,
      true,
    ]);
  });

  it("given a speech act when the worker is waiting for its presentation then it resumes only after recording it", async () => {
    const engine = inProcessEngine();
    await engine.startScene(
      aSetup({
        positions: [
          { x: 1, y: 1 },
          { x: 2, y: 1 },
        ],
      }),
    );
    await engine.stepScene(TAKE_TURN);
    const update = valueOf(
      await engine.stepScene({
        kind: "PLAYER_ACT",
        act: {
          act: "GREET",
          tone: "WARM",
          intensity: toBp(4000),
          volume: "NORMAL",
          targets: [BRUNO],
          topic: { type: "PERSON", person: BRUNO },
          isFalse: false,
        },
      }),
    );
    const staging = textRenderRequestSchema.parse(update.staging);
    const presentation: TextRenderRecord = {
      ...readyText(staging, "MISSING_KEY"),
      kind: "TEXT_RENDER",
      package: staging.package,
      displayLatencyMs: 0,
    };

    const waiting = await engine.stepScene(TAKE_TURN);
    const foreign = await engine.recordText("outra-sessao", presentation);
    const recorded = await engine.recordText(staging.conversationId, presentation);
    const resumed = await engine.stepScene(TAKE_TURN);

    expect([waiting.ok, foreign.ok, recorded.ok, resumed.ok]).toStrictEqual([
      false,
      false,
      true,
      true,
    ]);
  });
});
