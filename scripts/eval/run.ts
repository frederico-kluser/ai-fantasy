/** Runs an evaluation script through the same session API used by the worker. */
import { createFakeTextModel, validateLine } from "@ai-fantasy/ai";
import {
  advanceSession,
  endSlice,
  recordAiCall,
  startSession,
  startSliceSession,
  type EngineEvent,
  type EngineInput,
  type Presets,
  type Result,
  type SceneState,
  type Session,
  type SessionStep,
} from "@ai-fantasy/engine";

import type { GoldenScene, SceneInput, SceneScript, ScriptLine } from "./scenes.ts";

interface ChosenInput {
  readonly session: Session;
  readonly input: EngineInput | null;
}

/** Presentation and player reading are recorded around each deterministic engine step. */
export interface SceneDialogue {
  read(session: Session, line: ScriptLine): Promise<ChosenInput>;
  render(before: SceneState, step: SessionStep): Promise<Session>;
}

/** Creates fresh presentation state per slice. */
export type DialogueForSlice = (scene: GoldenScene, opening: Session) => SceneDialogue;

/** The opening, completed session and engine events of a played slice. */
export interface PlayedSlice {
  readonly opening: SceneState;
  readonly session: Session;
  readonly events: readonly EngineEvent[];
}

/** The runner stops with the failed scene/step when an engine input rejects a fixture. */
export function valueOf<T, E>(result: Result<T, E>, context: string): T {
  if (!result.ok) {
    throw new Error(
      `Erro: ${context} falhou (${JSON.stringify(result.error)}) — Solução: revise a cena e o roteiro.`,
    );
  }
  return result.value;
}

/** The recorded menu act supplied by the evaluation fixture in place of a model reading. */
export const scriptedRead: SceneDialogue["read"] = (session, { act, line }) =>
  Promise.resolve({
    session: recordAiCall(session, "systemOne", { line, act, source: "fixture" }),
    input: { kind: "PLAYER_ACT", act },
  });

function fakeDialogue(): SceneDialogue {
  const model = createFakeTextModel();
  return {
    read: scriptedRead,
    async render(_before, { session, result }) {
      const event = result.events.find((each) => each.kind === "RenderRequested");
      if (event === undefined) {
        return session;
      }
      const request = {
        system: "Encene o ato.",
        package: { act: event.label.act, tone: event.label.tone },
      };
      const answer = valueOf(await model.renderLine(request), "fala falsa");
      const line = valueOf(validateLine(answer.line, []), "validação da fala falsa");
      return recordAiCall(session, "textModel", { fact: event.fact, line, ...answer.usage });
    },
  };
}

async function playTurn(
  session: Session,
  input: SceneInput,
  dialogue: SceneDialogue,
  step: string,
) {
  const resolved =
    input?.kind === "PLAYER_LINE" ? await dialogue.read(session, input) : { session, input };
  const next = valueOf(advanceSession(resolved.session, resolved.input), step);
  return { session: await dialogue.render(session.state, next), events: next.result.events };
}

async function playSlice(
  opened: Session,
  script: SceneScript,
  dialogue: SceneDialogue,
  context: string,
): Promise<PlayedSlice> {
  let session = opened;
  const events: EngineEvent[] = [];
  const inputs = [...script.inputs, ...Array.from({ length: script.autoSteps }, () => null)];
  for (const [index, input] of inputs.entries()) {
    if (
      session.state.ended !== null ||
      (index >= script.inputs.length && session.state.awaiting !== null)
    ) {
      break;
    }
    const turn = await playTurn(session, input, dialogue, `${context}, passo ${String(index + 1)}`);
    session = turn.session;
    events.push(...turn.events);
  }
  return { opening: opened.state, session, events };
}

/** Plays the first slice and, when configured, reopens the campaign after the recorded interval. */
export async function runScene(
  presets: Presets,
  scene: GoldenScene,
  dialogueFor: DialogueForSlice = fakeDialogue,
): Promise<readonly PlayedSlice[]> {
  const opened = valueOf(startSession(presets, scene.setup), `${scene.id}, abertura`);
  const first = await playSlice(opened, scene.script, dialogueFor(scene, opened), scene.id);
  const next = scene.next;
  if (next === undefined) {
    return [first];
  }
  const campaign = valueOf(endSlice(first.session.state, next.gap), `${scene.id}, intervalo`);
  const continued = valueOf(
    startSliceSession(presets, campaign, next.setup, next.sceneSeed),
    `${scene.id}, reabertura`,
  );
  const second = await playSlice(continued, next.script, dialogueFor(scene, continued), scene.id);
  return [first, second];
}
