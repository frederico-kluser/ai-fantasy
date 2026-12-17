/** The worker's active session, advanced only by the engine (overview §6.2). */
import type { TextRenderRecord } from "@ai-fantasy/ai";
import {
  advanceSession,
  describeActError,
  err,
  fork,
  ok,
  parseSessionLog,
  replay,
  startSession,
  type EngineInput,
  type Presets,
  type Result,
  type SceneError,
  type SceneSetupData,
  type Session,
  type SessionLog,
  type StepError,
} from "@ai-fantasy/engine";

import { inspectSession } from "../inspector/projection.ts";
import {
  castProblem,
  openingProblem,
  readSceneSetup,
  setupProblems,
  type SceneSetup,
} from "../playground/setup.ts";
import { SceneStaging } from "../scene/staging/worker.ts";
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
import { ReplayCursor } from "./replay-cursor.ts";
import { recordSetupCalls, type SceneLaunchOptions } from "./scene-launch-options.ts";
import type { SceneStart, SceneUpdate } from "./scene-protocol.ts";
import { presentationEvents, sceneViewOf } from "./scene-view.ts";
import {
  archived,
  continued,
  openedSession,
  replayFailure,
  restarted,
  sessionFailure,
  withPresentation,
} from "./session-operations.ts";
import { presentationAt } from "./session-presentation.ts";
import type { CheckedSceneCommand, ScenePresentation, SceneResult } from "./session-protocol.ts";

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

type CurrentCommand = Exclude<CheckedSceneCommand, { kind: "load" | "next" | "seek" }>;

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
  private cursor: ReplayCursor | null = null;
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
    this.generation += 1;
    const opening = {
      grid: session.state.world.scene.grid,
      view: sceneViewOf(session, session.log.header.hash, this.generation),
    };
    const display = { ...presentationAt(session.log, 0), premise: options?.premise };
    this.replaceLive(withPresentation(session, display), setup.value.place, display);
    return ok(opening);
  }

  private sessionAt(point: PlayerInputPoint): Session | null {
    const session = this.session;
    return this.cursor === null &&
      this.generation === point.generation &&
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
    this.staging?.charge(input.response.record?.["costUsd"]);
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

  private steppableSession(): Result<Session, EngineFailure> {
    if (this.cursor !== null) {
      return err(sessionFailure("Ramifique o replay para jogar a partir dele."));
    }
    if (this.session === null) {
      return err({
        code: "STEP_REJECTED",
        problems: [{ path: "", message: "Comece uma cena pela ficha do playground." }],
      });
    }
    if (this.staging?.awaitingText === true) {
      return err({
        code: "STEP_REJECTED",
        problems: [{ path: "", message: "Espere a apresentação da fala atual." }],
      });
    }
    return ok(this.session);
  }

  /** Records an engine decision and returns the new view and its events. */
  step(
    input: EngineInput | null,
    reference?: PlayerLineReference,
  ): Result<SceneUpdate, EngineFailure> {
    const active = this.steppableSession();
    if (!active.ok) {
      return active;
    }
    const reading = this.currentReading(input, reference);
    if (!reading.ok) {
      return reading;
    }
    const before = active.value.state;
    const next = advanceSession(active.value, input);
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
      staging: this.staging?.request(before, result, playerLine) ?? null,
    };
    this.session = session;
    return ok(update);
  }

  /** Records a presentation for the pending step of the active live scene. */
  recordText(conversationId: string, record: TextRenderRecord): Result<true, EngineFailure> {
    const session =
      this.session === null || this.cursor !== null
        ? null
        : this.staging?.record(this.session, conversationId, record);
    if (session === undefined || session === null) {
      return err({
        code: "PRESENTATION_REJECTED",
        problems: [{ path: "", message: "A fala não pertence ao passo atual." }],
      });
    }
    this.session = session;
    return ok(true);
  }

  /** Reads, saves or plays a recording, keeping playback apart from live actions. */
  manage(command: CheckedSceneCommand): Result<SceneResult, EngineFailure> {
    if (command.kind === "load") {
      return this.load(command);
    }
    if (command.kind === "next" || command.kind === "seek") {
      return this.moveReplay(command);
    }
    const source = this.cursor?.current ?? this.session;
    if (source === null) {
      return err(sessionFailure("Abra uma fatia para usar este controle."));
    }
    const log = this.cursor?.log ?? source.log;
    return this.manageCurrent(command, source, log);
  }

  private manageCurrent(
    command: CurrentCommand,
    source: Session,
    log: SessionLog,
  ): Result<SceneResult, EngineFailure> {
    if (command.kind === "inspect") {
      return ok({ kind: "inspection", inspection: inspectSession(source, log) });
    }
    if (this.cursor === null && this.staging?.awaitingText === true) {
      return err(sessionFailure("Espere a apresentação da fala atual."));
    }
    if (command.kind === "fork") {
      const withDisplay = { ...log, header: { ...log.header, presentation: command.display } };
      const branched = fork(this.presets, withDisplay, command.step);
      return branched.ok
        ? ok(archived(branched.value, presentationAt(withDisplay, command.step)))
        : err(replayFailure(branched.error));
    }
    if (command.kind === "archive") {
      const selected = {
        ...log,
        entries: log.entries.filter((entry) => entry.step <= source.steps),
      };
      return ok(archived({ ...source, log: selected }, command.display));
    }
    if (this.cursor !== null) {
      return err(sessionFailure("Ramifique o replay para alterar a fatia."));
    }
    const next =
      command.kind === "continue"
        ? continued(this.presets, source, command)
        : restarted(this.presets, source, command);
    return this.acceptLive(next);
  }

  private load(
    command: Extract<CheckedSceneCommand, { kind: "load" }>,
  ): Result<SceneResult, EngineFailure> {
    const parsed = parseSessionLog(command.text);
    if (!parsed.ok) {
      return err(sessionFailure(`Gravação inválida na linha ${String(parsed.error.line)}.`));
    }
    const log = parsed.value;
    if (command.mode === "RESUME") {
      const resumed = replay(this.presets, log);
      return resumed.ok ? this.acceptLive(resumed) : err(replayFailure(resumed.error));
    }
    const created = fork(this.presets, log, 0);
    if (!created.ok) {
      return err(replayFailure(created.error));
    }
    const cursor = new ReplayCursor(this.presets, log, created.value);
    const result = openedSession(created.value, log, cursor.lastStep);
    this.generation += 1;
    this.cursor = cursor;
    return ok(result);
  }

  private moveReplay(
    command: Extract<CheckedSceneCommand, { kind: "next" | "seek" }>,
  ): Result<SceneResult, EngineFailure> {
    const { cursor } = this;
    if (cursor === null) {
      return err(sessionFailure("Abra uma gravação em modo de replay."));
    }
    const moved = command.kind === "next" ? cursor.next() : cursor.seek(command.step);
    return moved.ok
      ? ok(openedSession(moved.value, cursor.log, cursor.lastStep))
      : err(replayFailure(moved.error));
  }

  private acceptLive(result: Result<Session, EngineFailure>): Result<SceneResult, EngineFailure> {
    if (!result.ok) {
      return result;
    }
    this.generation += 1;
    const opened = openedSession(result.value, result.value.log, null, this.generation);
    this.replaceLive(result.value, opened.scene.setup.place, opened.scene.display);
    return ok(opened);
  }

  private replaceLive(session: Session, place: string, display: ScenePresentation): void {
    this.staging = new SceneStaging(session, place, display);
    this.session = session;
    this.cursor = null;
  }
}
