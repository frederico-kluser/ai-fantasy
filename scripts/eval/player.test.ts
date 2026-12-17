import assert from "node:assert/strict";

import { advanceSession, loadPresets, startSession, toBp, toCharacterId } from "@ai-fantasy/engine";
import { expect, it } from "vitest";

import { reviewedAct } from "./player.ts";
import { valueOf } from "./run.ts";
import { readScenes } from "./scenes.ts";

function accusation() {
  const scene = readScenes().find(({ id }) => id === "03-ultima-moeda");
  assert(scene);
  const line = scene.script.inputs.find((input) => input?.kind === "PLAYER_LINE");
  assert(line?.kind === "PLAYER_LINE");
  const presets = valueOf(loadPresets(), "catálogos");
  const opened = valueOf(startSession(presets, scene.setup), "abertura da cobrança");
  const player = valueOf(toCharacterId(0), "credora");
  const { session } = valueOf(
    advanceSession(opened, { kind: "TAKE_TURN", characterId: player }),
    "turno da credora",
  );
  return { session, intended: line.act };
}

it("given a complete reading with a different intensity when reviewing the scripted accusation then it keeps the model choice", () => {
  const { session, intended } = accusation();
  const candidate = { ...intended, intensity: toBp(5000) };

  expect(reviewedAct(session, intended, candidate)).toBe(candidate);
});

it("given a reading of a different act when reviewing the scripted accusation then it applies the planned correction", () => {
  const { session, intended } = accusation();
  const candidate = { ...intended, act: "TELL" } as const;

  expect(reviewedAct(session, intended, candidate)).toBe(intended);
});
