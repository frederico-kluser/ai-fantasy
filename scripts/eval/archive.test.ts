import assert from "node:assert/strict";

import { loadPresets, parseSessionLog, replay, sceneHash } from "@ai-fantasy/engine";
import { expect, it } from "vitest";

import { saveEvaluation } from "./archive.ts";
import type { LocalRequest } from "./local.ts";
import { runScene, valueOf } from "./run.ts";
import { readScenes } from "./scenes.ts";

it("given the scripted reunion when saving then both slices use the local campaign format and preserve the cast and premise", async () => {
  const saved: [string, string, string][] = [];
  const send: LocalRequest = (route, { type, body }) => {
    saved.push([route, type, body]);
    return Promise.resolve({ status: 204, body: "" });
  };
  const scene = readScenes().find(({ id }) => id === "05-tres-dias-fora");
  assert(scene);
  const presets = valueOf(loadPresets(), "catálogos");
  const slices = await runScene(presets, scene);

  await saveEvaluation(send, scene, "reencontro-teste", slices);

  const campaign = "/api/sessions/campaigns/reencontro-teste";
  expect(saved.map(([route, type]) => [route, type])).toEqual([
    [campaign, "application/json"],
    [`${campaign}/slices/1`, "application/x-ndjson"],
    [`${campaign}/slices/2`, "application/x-ndjson"],
  ]);
  const text = saved[2]?.[2] ?? "";
  const log = valueOf(parseSessionLog(text), "JSONL salvo");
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
