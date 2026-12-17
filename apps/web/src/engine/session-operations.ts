/** Checked opening, saving and presentation of the worker's sessions. */
import {
  endSlice,
  err,
  ok,
  serializeSessionLog,
  startSession,
  startSliceSession,
  type Presets,
  type ReplayError,
  type Result,
  type Session,
  type SessionLog,
} from "@ai-fantasy/engine";

import { stagingBudget } from "../scene/staging/history.ts";
import type { EngineFailure } from "./protocol.ts";
import type { CheckedSceneCommand, ScenePresentation, SceneResult } from "./session-protocol.ts";
import {
  continuingSetup,
  openingPresentation,
  presentationAt,
  settingOf,
} from "./session-presentation.ts";
import { sceneViewOf } from "./scene-view.ts";

/** Why a session action could not finish. */
export function sessionFailure(message: string): EngineFailure {
  return { code: "SESSION_REJECTED", problems: [{ path: "", message }] };
}

/** Explains the first unsuccessful replay check. */
export function replayFailure(error: ReplayError): EngineFailure {
  switch (error.code) {
    case "ENGINE_VERSION":
    case "PRESETS_VERSION":
      return sessionFailure(`Versão da gravação ${error.recorded}; versão atual ${error.current}.`);
    case "WORLD_MISMATCH":
      return sessionFailure("O mundo aberto tem um hash diferente do registrado.");
    case "HASH_MISMATCH":
      return sessionFailure(`O hash divergiu no passo ${String(error.step)}.`);
    case "SETUP_REJECTED":
      return sessionFailure("O motor recusou a configuração da gravação.");
    case "STEP_REJECTED":
      return sessionFailure(`O motor recusou a entrada do passo ${String(error.step)}.`);
    case "STEP_OUT_OF_RANGE":
      return sessionFailure(`Escolha um passo de 0 a ${String(error.steps)}.`);
  }
}

/** Uses a presentation snapshot independent of the state and its hashes. */
export function withPresentation(session: Session, presentation: ScenePresentation): Session {
  return { ...session, log: { ...session.log, header: { ...session.log.header, presentation } } };
}

/** The exact JSONL log and any campaign carried into the opening. */
export function archived(session: Session, display: ScenePresentation): SceneResult {
  const copy = withPresentation(session, display);
  return {
    kind: "archived",
    text: serializeSessionLog(copy.log),
    campaign: continuingSetup(copy.log.header)?.campaign ?? null,
  };
}

/** A session position presented to the scene page. */
export function openedSession(
  session: Session,
  recording: SessionLog = session.log,
  lastStep: number | null = null,
  generation?: number,
): Extract<SceneResult, { kind: "opened" }> {
  const { state, steps } = session;
  const entry = recording.entries.findLast((line) => line.kind === "step" && line.step === steps);
  const hash = entry?.kind === "step" ? entry.hash : recording.header.hash;
  return {
    kind: "opened",
    scene: {
      grid: state.world.scene.grid,
      view: sceneViewOf(session, hash, generation),
      setup: settingOf(recording.header),
      display: presentationAt(recording, steps),
      slice: state.world.slice + 1,
      continuation: continuingSetup(recording.header) !== null,
      lastStep,
      budgetExceeded: stagingBudget(recording, steps).budgetExceeded,
    },
  };
}

type Continuation = Extract<CheckedSceneCommand, { kind: "continue" }>;
type Restart = Extract<CheckedSceneCommand, { kind: "restart" }>;

/** Applies the chosen gap and starts a new log with the carried cast. */
export function continued(
  presets: Presets,
  session: Session,
  command: Continuation,
): Result<Session, EngineFailure> {
  const campaign = endSlice(session.state, command.gap);
  if (!campaign.ok) {
    return err(sessionFailure("O motor recusou o intervalo entre as fatias."));
  }
  const opening = startSliceSession(presets, campaign.value, command.settings, command.seed);
  if (!opening.ok) {
    return err(sessionFailure("O motor recusou a configuração da próxima fatia."));
  }
  return ok(withPresentation(opening.value, openingPresentation(command.display)));
}

/** Starts at tick zero with new seeds, carrying a continuation's campaign unchanged. */
export function restarted(
  presets: Presets,
  session: Session,
  command: Restart,
): Result<Session, EngineFailure> {
  const saved = continuingSetup(session.log.header);
  const opening =
    saved === null
      ? startSession(presets, { ...session.log.header.setup, seeds: command.seeds })
      : startSliceSession(presets, saved.campaign, saved.slice, command.seeds.sceneSeed);
  if (!opening.ok) {
    return err(sessionFailure("O motor recusou a abertura com as seeds escolhidas."));
  }
  return ok(withPresentation(opening.value, openingPresentation(command.display)));
}
