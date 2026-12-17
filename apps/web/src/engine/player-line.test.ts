import { advanceSession, startSession, toBp, toCharacterId } from "@ai-fantasy/engine";
import { describe, expect, it } from "vitest";

import { aSetup, errorOf, inProcessEngine, valueOf } from "../../test/support.ts";
import {
  finishPlayerLine,
  playerLineLogSchema,
  playerLineReadSchema,
  readingFor,
  recordRead,
} from "./player-line-log.ts";
import { playerInputContextSchema, type PlayerLineResponse } from "./player-line-protocol.ts";
import { PRESETS } from "./presets.ts";

const ANA = valueOf(toCharacterId(0));
const BRUNO = valueOf(toCharacterId(1));
const TURN = { kind: "TAKE_TURN", characterId: ANA } as const;
const SETUP = aSetup({
  positions: [
    { x: 1, y: 1 },
    { x: 2, y: 1 },
  ],
});
const ACT = {
  act: "GREET",
  tone: "WARM",
  targets: [BRUNO],
  topic: { type: "SMALL_TALK" },
  intensity: toBp(3000),
  volume: "NORMAL",
  isFalse: false,
} as const;
const PLAYER_ACT = { kind: "PLAYER_ACT", act: ACT } as const;
const RESPONSE: PlayerLineResponse = {
  outcome: "READ",
  reading: {
    act: "GREET",
    candidate: ACT,
    confidence: 9000,
    needsConfirmation: false,
    gaps: [],
    answers: {},
  },
  record: null,
};

describe("free player lines in the worker", () => {
  it("given the same act when submitting a recorded line then the step hash stays identical", async () => {
    const manual = inProcessEngine();
    const free = inProcessEngine();
    await manual.startScene(SETUP);
    await free.startScene(SETUP);
    await manual.stepScene(TURN);
    const waiting = valueOf(await free.stepScene(TURN));
    const { point } = playerInputContextSchema.parse(waiting.view.playerInput);
    const reading = valueOf(
      await free.recordPlayerLine({ point, line: "Bom dia, Bruno!", response: RESPONSE }),
    );

    const applied = valueOf(await free.stepScene(PLAYER_ACT, reading));
    const fromMenu = valueOf(await manual.stepScene(PLAYER_ACT));

    expect({ hash: applied.view.hash, line: applied.playerLine?.line }).toStrictEqual({
      hash: fromMenu.view.hash,
      line: "Bom dia, Bruno!",
    });
  });

  it("given a replacement scene with identical seeds when a reading arrives then its token is stale", async () => {
    const engine = inProcessEngine();
    await engine.startScene(SETUP);
    const first = valueOf(await engine.stepScene(TURN));
    const { point } = playerInputContextSchema.parse(first.view.playerInput);
    await engine.startScene(SETUP);
    const later = valueOf(await engine.stepScene(TURN));

    const read = await engine.recordPlayerLine({ point, line: "Olá.", response: RESPONSE });

    expect({ hash: later.view.hash, code: errorOf(read).code }).toStrictEqual({
      hash: first.view.hash,
      code: "PLAYER_INPUT_STALE",
    });
  });

  it("given a charged reading when correcting the act then the log links the correction and keeps one charge", () => {
    const session = valueOf(
      startSession(PRESETS, {
        cast: SETUP.cast,
        seeds: SETUP.seeds,
        place: SETUP.place,
        weather: SETUP.weather,
        startMinute: SETUP.startMinute,
        positions: SETUP.positions,
        player: SETUP.player,
      }),
    );
    const waiting = valueOf(advanceSession(session, TURN)).session;
    const recorded = recordRead(waiting, {
      point: { generation: 1, step: waiting.steps, player: ANA },
      line: "Bom dia, Bruno!",
      response: { ...RESPONSE, record: { costUsd: 0.001 } },
    });
    const reading = playerLineReadSchema.parse(
      readingFor(recorded.session, recorded.reference.readingId),
    );
    const act = { ...ACT, tone: "NEUTRAL" } as const;
    const resolved = valueOf(advanceSession(recorded.session, { kind: "PLAYER_ACT", act }));

    const result = finishPlayerLine(resolved, reading, act);
    const entries = result.session.log.entries
      .filter((entry) => entry.kind === "ai")
      .map((entry) => playerLineLogSchema.parse(entry.call));

    expect({
      recordedAt: recorded.session.steps,
      voiced: result.playerLine,
      entries,
    }).toMatchObject({
      recordedAt: waiting.steps,
      voiced: undefined,
      entries: [
        {
          kind: "PLAYER_LINE_READ",
          readingId: recorded.reference.readingId,
          record: { costUsd: 0.001 },
        },
        {
          kind: "PLAYER_LINE_APPLIED",
          readingId: recorded.reference.readingId,
          mode: "CORRECTED",
          act,
        },
      ],
    });
  });
});
