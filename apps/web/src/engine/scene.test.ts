import { readyText, textRenderRequestSchema, type TextRenderRecord } from "@ai-fantasy/ai";
import { toBp, toCharacterId } from "@ai-fantasy/engine";
import { describe, expect, it } from "vitest";

import { aSetup, errorOf, inProcessEngine, valueOf } from "../../test/support.ts";
import { commandResult } from "../sessions/control.ts";

const ANA = valueOf(toCharacterId(0));
const ABSENT = valueOf(toCharacterId(7));
const BRUNO = valueOf(toCharacterId(1));
const TAKE_TURN = { kind: "TAKE_TURN", characterId: ANA } as const;
const GREETING = {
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
} as const;
const PREMISE = "Chove na taverna.";
const NEIGHBORS = aSetup({
  positions: [
    { x: 1, y: 1 },
    { x: 2, y: 1 },
  ],
});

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
    const update = valueOf(await engine.stepScene(GREETING));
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

  it("given a scene launched from a premise when staging its first act then it carries the premise and prior charges", async () => {
    const engine = inProcessEngine();
    valueOf(
      await engine.startScene(
        aSetup({
          positions: [
            { x: 1, y: 1 },
            { x: 2, y: 1 },
          ],
        }),
        {
          premise: "Chove na taverna.",
          systemOneCalls: [{ costUsd: 0.01 }, { costUsd: null }, { costUsd: 0.02 }],
        },
      ),
    );
    valueOf(await engine.stepScene(TAKE_TURN));

    const update = valueOf(await engine.stepScene(GREETING));

    expect(update.staging).toMatchObject({
      spentUsd: 0.03,
      package: { premise: "Chove na taverna." },
    });
  });

  it("given a staged recording when resuming then staging inherits the earlier lines, premise and charges", async () => {
    const engine = inProcessEngine();
    await engine.startScene(NEIGHBORS, { premise: PREMISE, systemOneCalls: [{ costUsd: 0.01 }] });
    await engine.stepScene(TAKE_TURN);
    const first = valueOf(await engine.stepScene(GREETING));
    const request = textRenderRequestSchema.parse(first.staging);
    const line = { fala: "Já te esperava, Bruno.", gesto: "Ana acena." };
    valueOf(
      await engine.recordText(request.conversationId, {
        ...readyText(request, "BUDGET_EXCEEDED"),
        line,
        costUsd: 0.02,
        budgetExceeded: true,
        kind: "TEXT_RENDER",
        package: request.package,
        displayLatencyMs: 0,
      }),
    );
    const display = {
      formatVersion: 1 as const,
      cast: [
        { id: 0, name: "Ana" },
        { id: 1, name: "Bruno" },
      ],
      premise: PREMISE,
      transcript: [],
    };
    const { text } = valueOf(await commandResult(engine, { kind: "archive", display }, "archived"));

    const { scene } = valueOf(
      await commandResult(engine, { kind: "load", text, mode: "RESUME" }, "opened"),
    );
    await engine.stepScene(TAKE_TURN);
    const next = valueOf(await engine.stepScene(GREETING));

    expect({ notice: scene.budgetExceeded, request: next.staging }).toMatchObject({
      notice: true,
      request: {
        spentUsd: 0.03,
        package: {
          premise: PREMISE,
          speaker: { name: "Ana" },
          recentLines: [{ name: "Ana", ...line }],
        },
      },
    });
  });
});
