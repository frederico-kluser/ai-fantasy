/** The worker's active session, advanced only by the engine (overview §6.2). */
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
import {
  finishPlayerLine,
  readingFor,
  recordRead,
  type PlayerLineRead,
} from "./player-line-log.ts";
import type {
  PlayerInputPoint,
  PlayerLineReference,
  RecordPlayerLine,
} from "./player-line-protocol.ts";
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

const STALE_READING: EngineFailure = {
  code: "PLAYER_INPUT_STALE",
  problems: [{ path: "", message: "A leitura pertence a outra vez do jogador." }],
};

/** One running session per worker, with a value result for every requested change. */
export class SceneRunner {
  private session: Session | null = null;
  private generation = 0;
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
    this.generation += 1;
    const opening = {
      grid: session.state.world.scene.grid,
      view: sceneViewOf(session, session.log.header.hash, this.generation),
    };
    this.session = session;
    return ok(opening);
  }

  private sessionAt(point: PlayerInputPoint): Session | null {
    const session = this.session;
    return this.generation === point.generation &&
      session?.steps === point.step &&
      session.state.awaiting?.player === point.player
      ? session
      : null;
  }

  /** Records a model interpretation only while the same player decision still exists. */
  recordPlayerLine(input: RecordPlayerLine): Result<PlayerLineReference, EngineFailure> {
    const session = this.sessionAt(input.point);
    if (session === null) {
      return err(STALE_READING);
    }
    const recorded = recordRead(session, input);
    this.session = recorded.session;
    return ok(recorded.reference);
  }

  private currentReading(
    input: EngineInput | null,
    reference?: PlayerLineReference,
  ): Result<PlayerLineRead | null, EngineFailure> {
    if (reference === undefined) {
      return ok(null);
    }
    const session = this.sessionAt(reference.point);
    const reading = session === null ? undefined : readingFor(session, reference.readingId);
    return reading === undefined || input?.kind !== "PLAYER_ACT" ? err(STALE_READING) : ok(reading);
  }

  /** Records an engine decision and returns the new view and its events. */
  step(
    input: EngineInput | null,
    reference?: PlayerLineReference,
  ): Result<SceneUpdate, EngineFailure> {
    if (this.session === null) {
      return err({
        code: "STEP_REJECTED",
        problems: [{ path: "", message: "Comece uma cena pela ficha do playground." }],
      });
    }
    const reading = this.currentReading(input, reference);
    if (!reading.ok) {
      return reading;
    }
    const next = advanceSession(this.session, input);
    if (!next.ok) {
      return err(stepFailure(next.error));
    }
    const { result } = next.value;
    const { session, playerLine } = finishPlayerLine(
      next.value,
      reading.value,
      input?.kind === "PLAYER_ACT" ? input.act : null,
    );
    const update = {
      view: sceneViewOf(session, result.hash, this.generation),
      events: presentationEvents(result.events),
      ...(playerLine === undefined ? {} : { playerLine }),
    };
    this.session = session;
    return ok(update);
  }
}
