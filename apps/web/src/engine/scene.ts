/** The worker's active session, advanced only by the engine (overview §6.2). */
import type { TextRenderRecord } from "@ai-fantasy/ai";
import {
  advanceSession,
  describeActError,
  err,
  ok,
  startSession,
  type EngineInput,
  type Presets,
  type Result,
  type SceneError,
  type SceneSetupData,
  type Session,
  type StepError,
} from "@ai-fantasy/engine";

import {
  castProblem,
  openingProblem,
  readSceneSetup,
  setupProblems,
  type SceneSetup,
} from "../playground/setup.ts";
import { SceneStaging } from "../scene/staging/worker.ts";
import type { EngineFailure, Problem } from "./protocol.ts";
import { recordSetupCalls, type SceneLaunchOptions } from "./scene-launch-options.ts";
import type { SceneStart, SceneUpdate } from "./scene-protocol.ts";
import { presentationEvents, sceneViewOf } from "./scene-view.ts";

function setupFailure(problems: Problem[]): EngineFailure {
  return { code: "SETUP_REJECTED", problems };
}

function sceneFailure(error: SceneError): EngineFailure {
  switch (error.code) {
    case "INVALID_CAST":
      return setupFailure(error.errors.map(castProblem));
    case "INVALID_OPENING":
      return setupFailure([openingProblem(error.error)]);
    case "INVALID_SETUP":
      return setupFailure([...error.issues]);
    case "INVALID_PLAYER":
      return setupFailure([
        { path: "player", message: "O personagem do jogador não está no elenco." },
      ]);
  }
}

const STEP_MESSAGES = {
  SCENE_ENDED: "A fatia já terminou.",
  NOT_AWAITING: "O motor ainda não está esperando um ato do jogador.",
  NOT_THE_PLAYER: "O personagem do jogador não está mais na cena.",
} satisfies Record<Exclude<StepError["code"], "INVALID_ACT">, string>;

function stepFailure(error: StepError): EngineFailure {
  const message =
    error.code === "INVALID_ACT" ? describeActError(error.error) : STEP_MESSAGES[error.code];
  return { code: "STEP_REJECTED", problems: [{ path: "", message }] };
}

function engineSetupOf(setup: SceneSetup): SceneSetupData {
  const { seeds, cast, place, grid, naturalTag, weather, startMinute, positions, player } = setup;
  return { seeds, cast, place, grid, naturalTag, weather, startMinute, positions, player };
}

/** One running session per worker, with a value result for every requested change. */
export class SceneRunner {
  private session: Session | null = null;
  private staging: SceneStaging | null = null;
  private readonly presets: Presets;

  constructor(presets: Presets) {
    this.presets = presets;
  }

  /** Starts a new session from an accepted playground setup. */
  start(raw: unknown, options?: SceneLaunchOptions): Result<SceneStart, EngineFailure> {
    const setup = readSceneSetup(raw);
    if (!setup.ok) {
      return err(setupFailure(setup.error));
    }
    const opened = startSession(this.presets, engineSetupOf(setup.value));
    if (!opened.ok) {
      return err(sceneFailure(opened.error));
    }
    const session = recordSetupCalls(opened.value, options);
    const problems = setupProblems(setup.value, session.state.characters.length);
    if (problems.length > 0) {
      return err(setupFailure(problems));
    }
    const opening = {
      grid: session.state.world.scene.grid,
      view: sceneViewOf(session, session.log.header.hash),
    };
    this.session = session;
    this.staging = new SceneStaging(setup.value, this.presets, options);
    return ok(opening);
  }

  /** Records an engine decision and returns the new view and its events. */
  step(input: EngineInput | null): Result<SceneUpdate, EngineFailure> {
    if (this.session === null) {
      return err({
        code: "STEP_REJECTED",
        problems: [{ path: "", message: "Comece uma cena pela ficha do playground." }],
      });
    }
    if (this.staging?.awaitingText === true) {
      return err({
        code: "STEP_REJECTED",
        problems: [{ path: "", message: "A cena espera a encenação da fala atual." }],
      });
    }
    const before = this.session.state;
    const next = advanceSession(this.session, input);
    if (!next.ok) {
      return err(stepFailure(next.error));
    }
    const { session, result } = next.value;
    const update = {
      view: sceneViewOf(session, result.hash),
      events: presentationEvents(result.events),
      staging: this.staging?.request(before, result) ?? null,
    };
    this.session = session;
    return ok(update);
  }

  /** Keeps the rendered line in the log without changing the simulation. */
  recordText(conversationId: string, record: TextRenderRecord): Result<true, EngineFailure> {
    const session =
      this.session === null ? null : this.staging?.record(this.session, conversationId, record);
    if (session === null || session === undefined) {
      return err({
        code: "PRESENTATION_REJECTED",
        problems: [{ path: "fact", message: "A fala não corresponde ao ato aguardado." }],
      });
    }
    this.session = session;
    return ok(true);
  }
}
