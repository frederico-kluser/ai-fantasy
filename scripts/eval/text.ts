/** Stages golden scenes through the existing local text route. */
import {
  textRenderResultSchema,
  type TextRenderRecord,
  type TextRenderRequest,
} from "@ai-fantasy/ai";
import type { Session } from "@ai-fantasy/engine";

import { settingOf } from "../../apps/web/src/engine/session-presentation.ts";
import { SceneStaging } from "../../apps/web/src/scene/staging/worker.ts";
import { postLocal, type LocalRequest } from "./local.ts";
import type { SceneDialogue } from "./run.ts";
import { fixturePresentation, type GoldenScene } from "./scenes.ts";

interface TextRoute {
  readonly send: LocalRequest;
  readonly now: () => number;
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
  opening: Session,
  route: TextRoute,
): SceneDialogue["render"] {
  const { place } = settingOf(opening.log.header);
  const staging = new SceneStaging(opening, place, fixturePresentation(scene));
  return async (state, { session, result }) => {
    const request = staging.request(state, result);
    if (request === null) {
      return session;
    }
    const presentation = await stage(request, route);
    const recorded = staging.record(session, request.conversationId, presentation);
    if (recorded === null) {
      throw new Error(
        "Erro: a encenação não foi gravada — Solução: confira o ato pendente desta fatia.",
      );
    }
    return recorded;
  };
}
