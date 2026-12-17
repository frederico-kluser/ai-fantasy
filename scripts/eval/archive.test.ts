import assert from "node:assert/strict";

import { loadPresets, parseSessionLog, replay, sceneHash } from "@ai-fantasy/engine";
import { expect, it } from "vitest";

import { LOCAL_HOST, testApp } from "../../apps/server/test/support.ts";
import { saveEvaluation } from "./archive.ts";
import type { LocalRequest } from "./local.ts";
import { runScene, valueOf } from "./run.ts";
import { readScenes } from "./scenes.ts";

it("given the scripted reunion when saving then both slices use the local campaign format and preserve the cast and premise", async () => {
  const { app } = testApp();
  const send: LocalRequest = async (route, { method, type, body }) => {
    const response = await app.inject({
      method,
      url: route,
      headers: { host: LOCAL_HOST, "content-type": type },
      payload: body,
    });
    return { status: response.statusCode, body: response.body };
  };
  const scene = readScenes().find(({ id }) => id === "05-tres-dias-fora");
  assert(scene);
  const presets = valueOf(loadPresets(), "catálogos");
  const slices = await runScene(presets, scene);

  await saveEvaluation(send, scene, "reencontro-teste", slices);

  const headers = { host: LOCAL_HOST };
  const listing = await app.inject({ url: "/api/sessions/campaigns", headers });
  expect(listing.json<unknown>()).toEqual({
    campaigns: [{ id: "reencontro-teste", sliceIds: ["1", "2"] }],
  });
  const read = await app.inject({
    url: "/api/sessions/campaigns/reencontro-teste/slices/2",
    headers,
  });
  const log = valueOf(parseSessionLog(read.body), "JSONL salvo");
  const resumed = valueOf(replay(presets, log), "replay da gravação");
  const second = slices[1];
  assert(second);
  expect(log.header).toMatchObject({
    kind: "header",
    setup: { kind: "CONTINUATION" },
    presentation: {
      formatVersion: 1,
      cast: [{ name: "Iara" }, { name: "Nilo" }],
      premise: scene.premise,
      transcript: [{ id: "act-2", speaker: "Iara" }],
    },
  });
  expect(sceneHash(resumed.state)).toBe(sceneHash(second.session.state));
});
