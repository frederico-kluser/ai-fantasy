/** Reviewing a live reading against the intended act of the golden scene. */
import { canonicalize, sceneHash, step, type ActLabel, type Session } from "@ai-fantasy/engine";

import {
  finishPlayerLine,
  readingFor,
  recordRead,
  type PlayerLineRead,
} from "../../apps/web/src/engine/player-line-log.ts";
import { playerLineResponseSchema } from "../../apps/web/src/engine/player-line-protocol.ts";
import { sceneViewOf } from "../../apps/web/src/engine/scene-view.ts";
import { settingOf } from "../../apps/web/src/engine/session-presentation.ts";
import { playerLineRequest } from "../../apps/web/src/scene/player-input/client.ts";
import { postLocal, type LocalRequest } from "./local.ts";
import type { SceneDialogue } from "./run.ts";
import { fixturePresentation, type GoldenScene, type ScriptLine } from "./scenes.ts";
import { textStage, type TextRoute } from "./text.ts";

function intentionOf(label: ActLabel): string {
  return canonicalize({ ...label, intensity: 0 });
}

/** Accepts the model's intensity when its intent matches the script and the engine accepts it. */
export function reviewedAct(
  session: Session,
  intended: ActLabel,
  candidate: ActLabel | null,
): ActLabel {
  if (candidate === null || intentionOf(candidate) !== intentionOf(intended)) {
    return intended;
  }
  return step(session.state, { kind: "PLAYER_ACT", act: candidate }).ok ? candidate : intended;
}

async function readScriptLine(
  session: Session,
  scene: GoldenScene,
  submission: ScriptLine,
  send: LocalRequest,
) {
  const view = sceneViewOf(session, sceneHash(session.state), 0);
  const { menu, playerInput } = view;
  if (menu === null || playerInput === undefined) {
    throw new Error("Erro: a cena não espera uma fala — Solução: confira o turno no roteiro.");
  }
  const { cast } = fixturePresentation(scene);
  const setup = settingOf(session.log.header);
  const prompt = playerLineRequest(submission.line, { setup, cast, view }, menu, playerInput);
  const response = playerLineResponseSchema.parse(
    await postLocal(send, "/api/som/player-line", prompt),
  );
  const candidate =
    response.outcome === "READ" && response.reading.gaps.length === 0
      ? response.reading.candidate
      : null;
  const act = reviewedAct(session, submission.act, candidate);
  const recorded = recordRead(session, {
    point: playerInput.point,
    line: submission.line,
    response,
  });
  const reading = readingFor(recorded.session, recorded.reference.readingId);
  if (reading === undefined) {
    throw new Error("Erro: a leitura não foi gravada — Solução: confira a resposta do SOM.");
  }
  return { reading, act, session: recorded.session };
}

/** Uses the site's reading, correction, staging and session records with a local HTTP connection. */
export function liveDialogue(
  scene: GoldenScene,
  opening: Session,
  route: TextRoute,
): SceneDialogue {
  const text = textStage(scene, opening, route);
  let pending: { readonly reading: PlayerLineRead; readonly act: ActLabel } | null = null;
  return {
    async read(session, line) {
      const chosen = await readScriptLine(session, scene, line, route.send);
      pending = chosen;
      text.charge(chosen.reading.record?.["costUsd"]);
      return { session: chosen.session, input: { kind: "PLAYER_ACT", act: chosen.act } };
    },
    render(before, next) {
      const { session, playerLine } = finishPlayerLine(
        next,
        pending?.reading ?? null,
        pending?.act ?? null,
      );
      pending = null;
      return text.render(before, { ...next, session }, playerLine);
    },
  };
}
