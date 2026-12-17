/** Manual entry point for recording golden scenes with the configured models. */
import { loadPresets } from "@ai-fantasy/engine";

import { saveEvaluation } from "./archive.ts";
import { openEvaluationServer } from "./local.ts";
import { liveDialogue } from "./player.ts";
import { runScene, valueOf } from "./run.ts";
import { readScenes, type GoldenScene } from "./scenes.ts";

function selectedScenes(ids: readonly string[]): GoldenScene[] {
  const scenes = readScenes();
  if (ids.length === 0) {
    return scenes;
  }
  return [...new Set(ids)].map((id) => {
    const scene = scenes.find((fixture) => fixture.id === id);
    if (scene === undefined) {
      throw new Error(
        `Erro: cena ${id} desconhecida — Solução: use um id listado em eval/README.md.`,
      );
    }
    return scene;
  });
}

async function recordScenes(ids: readonly string[]): Promise<void> {
  const scenes = selectedScenes(ids);
  const presets = valueOf(loadPresets(), "catálogos");
  const server = await openEvaluationServer();
  try {
    for (const scene of scenes) {
      const campaignId = crypto.randomUUID();
      const slices = await runScene(presets, scene, (config, opening) =>
        liveDialogue(config, opening, { send: server.send, now: () => performance.now() }),
      );
      await saveEvaluation(server.send, scene, campaignId, slices);
      console.log(`${scene.id} gravada em data/campaigns/${campaignId}`);
    }
  } finally {
    await server.close();
  }
}

if (import.meta.main) {
  try {
    await recordScenes(process.argv.slice(2));
  } catch (error) {
    const detail = error instanceof Error ? error.message : "falha desconhecida";
    console.error(
      detail.startsWith("Erro:")
        ? detail
        : `Erro: ${detail} — Solução: confira a cena e a configuração do servidor local.`,
    );
    process.exitCode = 1;
  }
}
