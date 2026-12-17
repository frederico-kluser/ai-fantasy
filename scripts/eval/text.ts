/** Stages golden scenes through the existing local text route. */
import {
  buildStagingPackage,
  textRenderResultSchema,
  type EarlierLine,
  type TextRenderRecord,
  type TextRenderRequest,
} from "@ai-fantasy/ai";
import { recordAiCall, toCharacterId, type CharacterIdentity } from "@ai-fantasy/engine";

import { postLocal, type LocalRequest } from "./local.ts";
import { valueOf, type SceneDialogue } from "./run.ts";
import type { GoldenScene } from "./scenes.ts";

interface TextRoute {
  readonly send: LocalRequest;
  readonly now: () => number;
  readonly conversationId: string;
}

/** Presentation stays outside the engine state, including on a continuing slice. */
export function sceneIdentities(scene: GoldenScene): CharacterIdentity[] {
  return scene.setup.cast.characters.map(({ archetype, identity }, index) => ({
    ...identity,
    archetype,
    id: valueOf(toCharacterId(index), "identidade do elenco"),
  }));
}

async function stage(request: TextRenderRequest, route: TextRoute): Promise<TextRenderRecord> {
  const start = route.now();
  const body = await postLocal(route.send, "/api/text/render", request);
  const result = textRenderResultSchema.parse(body);
  if (result.fact !== request.fact) {
    throw new Error(
      "Erro: a fala pertence a outro ato — Solução: confira a resposta da rota de encenação.",
    );
  }
  return {
    ...result,
    kind: "TEXT_RENDER",
    package: request.package,
    displayLatencyMs: Math.round(route.now() - start),
  };
}

/** Keeps the recent lines and the charged usage while playing one slice. */
export function textStage(
  scene: GoldenScene,
  slice: number,
  route: TextRoute,
): SceneDialogue["render"] {
  const recentLines: EarlierLine[] = [];
  const identities = sceneIdentities(scene);
  const place = slice === 0 ? scene.setup.place : (scene.next?.setup.place ?? scene.setup.place);
  let spentUsd = 0;
  return async (state, { session, result }) => {
    const event = result.events.find((entry) => entry.kind === "RenderRequested");
    if (event === undefined) {
      return session;
    }
    const context = valueOf(
      buildStagingPackage({
        state,
        event,
        events: result.events,
        identities,
        place,
        premise: scene.premise,
        recentLines,
      }),
      "pacote de encenação",
    );
    const request = { ...context, conversationId: route.conversationId, spentUsd };
    const presentation = await stage(request, route);
    recentLines.push({
      fact: event.fact,
      name: context.package.speaker.name,
      ...presentation.line,
    });
    spentUsd += presentation.costUsd;
    return recordAiCall(session, "textModel", { ...presentation });
  };
}
