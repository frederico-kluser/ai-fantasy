import assert from "node:assert/strict";

import { textRenderRecordSchema } from "@ai-fantasy/ai";
import { loadPresets, sceneHash } from "@ai-fantasy/engine";
import { expect, it, onTestFinished } from "vitest";

import { aiRoutes } from "../../apps/server/src/ai.ts";
import { loadConfig } from "../../apps/server/src/config.ts";
import { buildApp } from "../../apps/server/src/server.ts";
import { playerLineAppliedSchema } from "../../apps/web/src/engine/player-line-log.ts";
import type { LocalRequest } from "./local.ts";
import { liveDialogue } from "./player.ts";
import { runScene, valueOf } from "./run.ts";
import { readScenes } from "./scenes.ts";

it("given the evaluation runner with both fake routes when playing then it records the corrections and staging against the same engine result", async () => {
  const config = valueOf(loadConfig({ AI_MODE: "fake" }, process.cwd()), "servidor falso");
  const app = buildApp({
    config,
    webDistDir: "",
    plugins: [aiRoutes({ now: () => 0 })],
  });
  onTestFinished(() => app.close());
  const send: LocalRequest = async (route, { method, type, body }) => {
    const response = await app.inject({
      method,
      url: route,
      headers: { host: `127.0.0.1:${String(config.port)}`, "content-type": type },
      payload: body,
    });
    return { status: response.statusCode, body: response.body };
  };
  const presets = valueOf(loadPresets(), "catálogos");
  const scene = readScenes().find(({ id }) => id === "03-ultima-moeda");
  assert(scene);

  const [fake] = await runScene(presets, scene);
  const [staged] = await runScene(presets, scene, (config, opening) =>
    liveDialogue(config, opening, { send, now: () => 0 }),
  );
  assert(fake && staged);
  const event = fake.events.find((entry) => entry.kind === "RenderRequested");
  assert(event);
  const log = staged.session.log.entries.find(
    (entry) => entry.kind === "ai" && entry.role === "textModel",
  );
  expect(log).toMatchObject({ kind: "ai", role: "textModel" });
  expect(textRenderRecordSchema.safeParse(log?.kind === "ai" && log.call).data).toMatchObject({
    kind: "TEXT_RENDER",
    fact: event.fact,
    outcome: "MODEL",
    line: { fala: "Estou ouvindo.", gesto: "Inclina a cabeça." },
    package: { premise: scene.premise },
    displayLatencyMs: 0,
  });
  const applications = staged.session.log.entries
    .filter((entry) => entry.kind === "ai")
    .filter((entry) => entry.role === "systemOne")
    .map((entry) => playerLineAppliedSchema.safeParse(entry.call).data)
    .filter((applied) => applied !== undefined);
  expect(applications.map(({ mode }) => mode)).toEqual(["CORRECTED", "CORRECTED"]);
  expect(sceneHash(staged.session.state)).toBe(sceneHash(fake.session.state));
});
