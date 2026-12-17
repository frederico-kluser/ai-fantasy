import assert from "node:assert/strict";

import { textRenderRecordSchema } from "@ai-fantasy/ai";
import { loadPresets, sceneHash } from "@ai-fantasy/engine";
import { expect, it, onTestFinished } from "vitest";

import { aiRoutes } from "../../apps/server/src/ai.ts";
import { loadConfig } from "../../apps/server/src/config.ts";
import { buildApp } from "../../apps/server/src/server.ts";
import type { LocalRequest } from "./local.ts";
import { runScene, scriptedRead, valueOf } from "./run.ts";
import { readScenes } from "./scenes.ts";
import { textStage } from "./text.ts";

it("given a golden act when staged through the fake text route then its presentation is recorded and the motor hash matches the golden", async () => {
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
  const scene = readScenes().find(({ id }) => id === "01-convite-no-balcao");
  assert(scene);

  const [fake] = await runScene(presets, scene);
  const [staged] = await runScene(presets, scene, (config, slice) => ({
    read: scriptedRead,
    render: textStage(config, slice, { send, now: () => 0, conversationId: "ouro-taverna" }),
  }));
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
  expect(sceneHash(staged.session.state)).toBe(sceneHash(fake.session.state));
});
