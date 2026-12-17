import {
  advanceSession,
  serializeSessionLog,
  startSession,
  toBp,
  toCharacterId,
} from "@ai-fantasy/engine";
import { describe, expect, it } from "vitest";

import { aSetup, errorOf, inProcessEngine, valueOf } from "../../test/support.ts";
import { commandResult } from "../sessions/control.ts";
import type { EngineClient } from "./client.ts";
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

const LINE = "Bom dia, Bruno!";
const DISPLAY = {
  formatVersion: 1 as const,
  cast: [
    { id: 0, name: "Ana" },
    { id: 1, name: "Bruno" },
  ],
  transcript: [],
};
const CORRECTION = { ...ACT, tone: "NEUTRAL" } as const;
const CHARGED_READ = { ...RESPONSE, record: { costUsd: 0.01 } };

async function readGreeting(engine: EngineClient) {
  const waiting = valueOf(await engine.stepScene(TURN));
  const { point } = playerInputContextSchema.parse(waiting.view.playerInput);
  return valueOf(await engine.recordPlayerLine({ point, line: LINE, response: CHARGED_READ }));
}

function waitingSession() {
  const { seeds, cast, place, grid, naturalTag, weather, startMinute, positions, player } = SETUP;
  const started = valueOf(
    startSession(PRESETS, {
      seeds,
      cast,
      place,
      grid,
      naturalTag,
      weather,
      startMinute,
      positions,
      player,
    }),
  );
  return valueOf(advanceSession(started, TURN)).session;
}

function appliedRecording() {
  const waiting = waitingSession();
  const recorded = recordRead(waiting, {
    point: { generation: 1, step: waiting.steps, player: ANA },
    line: LINE,
    response: CHARGED_READ,
  });
  const read = playerLineReadSchema.parse(
    readingFor(recorded.session, recorded.reference.readingId),
  );
  const step = valueOf(advanceSession(recorded.session, PLAYER_ACT));
  return finishPlayerLine(step, read, ACT).session;
}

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

    expect({
      hash: applied.view.hash,
      line: applied.playerLine?.line,
      staging: applied.staging,
    }).toStrictEqual({
      hash: fromMenu.view.hash,
      line: LINE,
      staging: null,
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

  it("given a charged reading when staging a corrected speech then it includes the charge and the earlier original line", async () => {
    const engine = inProcessEngine();
    await engine.startScene(SETUP, { systemOneCalls: [{ costUsd: 0.01 }] });
    const first = await readGreeting(engine);
    await engine.stepScene(PLAYER_ACT, first);
    const second = await readGreeting(engine);

    const corrected = valueOf(
      await engine.stepScene({ kind: "PLAYER_ACT", act: CORRECTION }, second),
    );

    expect({ playerLine: corrected.playerLine, staging: corrected.staging }).toMatchObject({
      playerLine: undefined,
      staging: {
        spentUsd: 0.03,
        package: { recentLines: [{ name: "Ana", fala: LINE, gesto: "" }] },
      },
    });
  });

  it("given a recording at the same player decision when replaying and resuming it then earlier requests stay stale", async () => {
    const engine = inProcessEngine();
    await engine.startScene(SETUP);
    const reference = await readGreeting(engine);
    const { text } = valueOf(
      await commandResult(engine, { kind: "archive", display: DISPLAY }, "archived"),
    );
    const reading = { point: reference.point, line: LINE, response: RESPONSE } as const;
    await engine.manageScene({ kind: "load", text, mode: "REPLAY" });
    const replay = valueOf(await commandResult(engine, { kind: "next" }, "opened"));
    const inReplay = await engine.recordPlayerLine(reading);

    const resume = valueOf(
      await commandResult(engine, { kind: "load", text, mode: "RESUME" }, "opened"),
    );
    const afterResume = await engine.stepScene(PLAYER_ACT, reference);
    const { point } = playerInputContextSchema.parse(resume.scene.view.playerInput);
    const current = await engine.recordPlayerLine({ ...reading, point });

    expect([replay.scene.view.playerInput, inReplay, afterResume, current.ok]).toMatchObject([
      undefined,
      { ok: false, error: { code: "PLAYER_INPUT_STALE" } },
      { ok: false, error: { code: "PLAYER_INPUT_STALE" } },
      true,
    ]);
  });

  it("given a recorded authored line when seeking without a transcript snapshot then replay recovers the line", async () => {
    const recording = appliedRecording();
    const engine = inProcessEngine();
    const text = serializeSessionLog(recording.log);
    await engine.manageScene({ kind: "load", text, mode: "REPLAY" });

    const replay = valueOf(
      await commandResult(engine, { kind: "seek", step: recording.steps }, "opened"),
    );

    expect(replay.scene.display.transcript).toMatchObject([{ speaker: "Ana", fala: LINE }]);
  });

  it("given a saved authored line when resuming then staging recovers its context and charges", async () => {
    const recording = appliedRecording();
    const engine = inProcessEngine();
    const text = serializeSessionLog(recording.log);
    await engine.manageScene({ kind: "load", text, mode: "RESUME" });
    await engine.stepScene(TURN);

    const next = valueOf(await engine.stepScene(PLAYER_ACT));

    expect(next.staging).toMatchObject({
      spentUsd: 0.01,
      package: { recentLines: [{ name: "Ana", fala: LINE, gesto: "" }] },
    });
  });

  it("given a charged reading when correcting the act then the log links the correction and keeps one charge", () => {
    const waiting = waitingSession();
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
