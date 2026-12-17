/** Reads the versioned golden scene fixtures using the engine's input schemas. */
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import {
  actLabelSchema,
  castInputSchema,
  engineInputSchema,
  sceneSetupSchema,
  sliceSetupSchema,
  timeGapSchema,
} from "@ai-fantasy/engine";
import { z } from "zod";

import type { ScenePresentation } from "../../apps/web/src/engine/session-protocol.ts";

const DIRECTORY = fileURLToPath(new URL("../../eval/scenes/", import.meta.url));
const text = z.string().trim().min(1);
const playerLine = z.strictObject({
  kind: z.literal("PLAYER_LINE"),
  line: text,
  act: actLabelSchema,
});
const script = z.strictObject({
  inputs: z.array(z.union([engineInputSchema, playerLine]).nullable()).default(() => []),
  autoSteps: z.int().nonnegative().default(0),
});

const sceneSchema = z.strictObject({
  id: z.string().regex(/^[0-9]{2}-[a-z0-9-]+$/u),
  setting: z.enum(["tavern", "kitchen", "forest", "office", "spacecraft"]),
  title: text,
  premise: text,
  setup: sceneSetupSchema.extend({ cast: castInputSchema }),
  script,
  next: z
    .strictObject({
      gap: timeGapSchema,
      setup: sliceSetupSchema,
      sceneSeed: sceneSetupSchema.shape.seeds.shape.sceneSeed,
      script,
    })
    .optional(),
});

/** One validated scene fixture, with a deterministic script for each slice. */
export type GoldenScene = z.output<typeof sceneSchema>;
/** A script can submit an engine input, a fictional line with its menu act, or no input. */
export type SceneInput = z.output<typeof script>["inputs"][number];
export type SceneScript = z.output<typeof script>;
export type ScriptLine = z.output<typeof playerLine>;

/** Names and premise are presentation beside the engine's seeds and cast. */
export function fixturePresentation(scene: GoldenScene): ScenePresentation {
  const cast = scene.setup.cast.characters.map(({ identity, archetype }, id) => ({
    id,
    archetype,
    ...identity,
  }));
  return { formatVersion: 1, premise: scene.premise, cast, transcript: [] };
}

function readScene(file: string): GoldenScene {
  try {
    const raw: unknown = JSON.parse(readFileSync(join(DIRECTORY, file), "utf8"));
    const scene = sceneSchema.parse(raw);
    if (`${scene.id}.json` !== file) {
      throw new Error("O nome do arquivo precisa coincidir com o id da cena.");
    }
    return scene;
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    throw new Error(
      `Erro: fixture ${file} inválida (${detail}) — Solução: revise a configuração da cena.`,
      { cause: error },
    );
  }
}

/** Reads every fixture in id order and checks it against the shared schemas. */
export function readScenes(): GoldenScene[] {
  return readdirSync(DIRECTORY)
    .filter((file) => file.endsWith(".json"))
    .sort()
    .map(readScene);
}
