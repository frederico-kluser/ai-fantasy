import assert from "node:assert/strict";

import { advanceSession, loadPresets, startSession, toBp, toCharacterId } from "@ai-fantasy/engine";
import { expect, it, vi } from "vitest";

import type { LocalRequest } from "./local.ts";
import { liveDialogue, reviewedAct } from "./player.ts";
import { valueOf } from "./run.ts";
import { readScenes } from "./scenes.ts";

function waitingScene(id: string) {
  const scene = readScenes().find((fixture) => fixture.id === id);
  assert(scene);
  const line = scene.script.inputs.find((input) => input?.kind === "PLAYER_LINE");
  assert(line?.kind === "PLAYER_LINE");
  const presets = valueOf(loadPresets(), "catálogos");
  const opened = valueOf(startSession(presets, scene.setup), "abertura da cena");
  const player = valueOf(toCharacterId(0), "personagem do jogador");
  const { session } = valueOf(
    advanceSession(opened, { kind: "TAKE_TURN", characterId: player }),
    "turno do jogador",
  );
  return { session, line, scene };
}

it("given a complete reading with a different intensity when reviewing the scripted accusation then it keeps the model choice", () => {
  const {
    session,
    line: { act: intended },
  } = waitingScene("03-ultima-moeda");
  const candidate = { ...intended, intensity: toBp(5000) };

  expect(reviewedAct(session, intended, candidate)).toBe(candidate);
});

it("given a reading of a different act when reviewing the scripted accusation then it applies the planned correction", () => {
  const {
    session,
    line: { act: intended },
  } = waitingScene("03-ultima-moeda");
  const candidate = { ...intended, act: "TELL" } as const;

  expect(reviewedAct(session, intended, candidate)).toBe(intended);
});

it("given a shelter in a forest when reading the line then the natural setting reaches the SOM", async () => {
  const { session, line, scene } = waitingScene("12-escuta-na-trilha");
  const send = vi.fn<LocalRequest>().mockResolvedValue({
    status: 200,
    body: JSON.stringify({
      outcome: "MENU",
      failure: { kind: "TEST" },
      message: "Menu",
      record: null,
    }),
  });

  await liveDialogue(scene, session, { send, now: () => 0 }).read(session, line);

  const request = send.mock.calls[0]?.[1];
  assert(request);
  const payload: unknown = JSON.parse(request.body);
  assert(typeof payload === "object" && payload !== null && "scene" in payload);
  expect(payload.scene).toContain("ambiente natural: floresta");
});
