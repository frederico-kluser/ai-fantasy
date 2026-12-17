import { describe, expect, it } from "vitest";

import { aSetup, errorOf, inProcessEngine, valueOf } from "../../test/support.ts";
import { commandResult } from "../sessions/control.ts";

const SETUP = aSetup({
  player: null,
  positions: [
    { x: 1, y: 1 },
    { x: 2, y: 1 },
  ],
});
const DISPLAY = {
  formatVersion: 1 as const,
  cast: [
    { id: 0, name: "Ana" },
    { id: 1, name: "Bruno" },
  ],
  transcript: [],
};

describe("scene session actions", () => {
  it("given a bad archive when loading then the active session is kept", async () => {
    const engine = inProcessEngine();
    await engine.startScene(aSetup());
    const first = valueOf(await engine.stepScene(null));
    const failed = errorOf(
      await engine.manageScene({ kind: "load", text: "{}\n", mode: "REPLAY" }),
    );

    const next = valueOf(await engine.stepScene(null));

    expect([failed.code, next.view.steps]).toStrictEqual([
      "SESSION_REJECTED",
      first.view.steps + 1,
    ]);
  });

  it("given a saved step when replaying it then its hash matches and live input is refused", async () => {
    const engine = inProcessEngine();
    await engine.startScene(SETUP);
    const played = valueOf(await engine.stepScene(null));
    const archive = valueOf(
      await commandResult(engine, { kind: "archive", display: DISPLAY }, "archived"),
    );
    await engine.manageScene({ kind: "load", text: archive.text, mode: "REPLAY" });

    const next = valueOf(await commandResult(engine, { kind: "next" }, "opened"));
    const blocked = errorOf(await engine.stepScene(null));

    expect([next.scene.view.hash, next.scene.lastStep, blocked.code]).toStrictEqual([
      played.view.hash,
      1,
      "SESSION_REJECTED",
    ]);
  });

  it("given a recording with later steps when forking at zero then the archive keeps only the prefix", async () => {
    const engine = inProcessEngine();
    const opening = valueOf(await engine.startScene(SETUP));
    await engine.stepScene(null);
    await engine.stepScene(null);

    const branch = valueOf(
      await commandResult(engine, { kind: "fork", step: 0, display: DISPLAY }, "archived"),
    );
    const resumed = valueOf(
      await commandResult(engine, { kind: "load", text: branch.text, mode: "RESUME" }, "opened"),
    );

    expect([
      resumed.scene.view.steps,
      resumed.scene.view.hash,
      resumed.scene.display.transcript,
    ]).toStrictEqual([0, opening.view.hash, []]);
  });

  it("given a continuing slice when reopening then its identities and symbolic campaign are retained", async () => {
    const engine = inProcessEngine();
    await engine.startScene(SETUP);
    await engine.stepScene(null);
    const next = valueOf(
      await commandResult(
        engine,
        {
          kind: "continue",
          display: { ...DISPLAY, premise: "A conversa recomeça na taverna." },
          settings: { place: SETUP.place, weather: SETUP.weather, startMinute: SETUP.startMinute },
          gap: { hours: 72, together: [] },
          seed: 8,
        },
        "opened",
      ),
    );
    const archive = valueOf(
      await commandResult(engine, { kind: "archive", display: next.scene.display }, "archived"),
    );

    const loaded = valueOf(
      await commandResult(engine, { kind: "load", text: archive.text, mode: "RESUME" }, "opened"),
    );

    expect([
      archive.campaign?.nextSlice,
      loaded.scene.display,
      loaded.scene.view.hash,
    ]).toStrictEqual([1, next.scene.display, next.scene.view.hash]);
  });
});
