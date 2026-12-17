/** The scene kept in the app across routes (overview §6.2). */
import type { TextRenderRecord, TextRenderRequest } from "@ai-fantasy/ai";
import { castInputSchema, type EngineInput } from "@ai-fantasy/engine";
import { useCallback, useRef, useState, type Dispatch, type SetStateAction } from "react";

import type { EngineAnswer, EngineClient } from "../engine/client.ts";
import type { PlayerLineReference, RecordPlayerLine } from "../engine/player-line-protocol.ts";
import type { Problem, SetupReview } from "../engine/protocol.ts";
import type { SceneLaunchOptions } from "../engine/scene-launch-options.ts";
import type { SceneStart, SceneUpdate, SceneView } from "../engine/scene-protocol.ts";
import type { SceneCommand, ScenePresentation, SceneSetting } from "../engine/session-protocol.ts";
import type { Evaluation } from "../evaluation/ratings.ts";
import type { SceneSetup } from "../playground/setup.ts";
import { newLocation, sessionProblem, type SceneLocation } from "../sessions/api.ts";
import {
  commandResult,
  continueScene,
  forkScene,
  loadScene,
  moveReplay,
  readArchive,
  restartScene,
  saveScene,
  type NextSlice,
} from "../sessions/control.ts";
import { stageLine } from "./staging/client.ts";
import { nameReader, presentEvent, type TranscriptEntry } from "./transcript.ts";

/** A scene's current projection and its accumulated presentation. */
export interface SceneData extends SceneStart {
  readonly setup: SceneSetting;
  readonly cast: ScenePresentation["cast"];
  readonly premise?: string | undefined;
  readonly transcript: readonly TranscriptEntry[];
  readonly evaluation?: Evaluation | undefined;
  readonly location: SceneLocation;
  readonly slice: number;
  readonly continuation: boolean;
  readonly lastStep: number | null;
  readonly budgetExceeded: boolean;
}

function updated(scene: SceneData, update: SceneUpdate, text: TextRenderRecord | null): SceneData {
  const nameOf = nameReader(scene.cast);
  const entries = update.events.map((event) =>
    presentEvent(
      event,
      nameOf,
      update.view.steps,
      event.kind === "ActResolved" && event.fact === text?.fact ? text.line : undefined,
      update.playerLine,
    ),
  );
  return {
    ...scene,
    view: update.view,
    transcript: [...scene.transcript, ...entries],
    budgetExceeded: scene.budgetExceeded || text?.budgetExceeded === true,
  };
}

type RequestKind = "start" | "step" | "session";

interface SceneFailure {
  readonly kind: RequestKind;
  readonly problems: readonly Problem[];
}

function useSceneRequests() {
  const inFlight = useRef(false);
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<SceneFailure | null>(null);
  // Opening a new session, autoplay and clicks all use the same lock.
  const ask = useCallback(
    async <T>(
      kind: RequestKind,
      request: () => Promise<EngineAnswer<T>>,
      accept: (value: T) => void | Promise<void>,
    ) => {
      if (inFlight.current) {
        return null;
      }
      inFlight.current = true;
      setBusy(true);
      setFailure(null);
      try {
        const answer = await request();
        if (!answer.ok) {
          setFailure({ kind, problems: answer.error.problems });
          return null;
        }
        await accept(answer.value);
        return answer.value;
      } finally {
        inFlight.current = false;
        setBusy(false);
      }
    },
    [],
  );
  return { ask, busy, failure };
}

function freshScene(
  opened: SceneStart,
  setup: SceneSetup,
  review: SetupReview,
  options?: SceneLaunchOptions,
): SceneData {
  const { characters } = castInputSchema.parse(setup.cast);
  return {
    ...opened,
    setup,
    premise: options?.premise,
    cast: review.characters.map(({ id, name }) => {
      const member = characters[id];
      return member === undefined
        ? { id, name }
        : { id, ...member.identity, archetype: member.archetype };
    }),
    transcript: [],
    location: newLocation(),
    slice: 1,
    continuation: false,
    lastStep: null,
    budgetExceeded: false,
  };
}

interface SessionActionsProps {
  readonly scene: SceneData | null;
  readonly setScene: Dispatch<SetStateAction<SceneData | null>>;
  readonly engine: EngineClient;
  readonly ask: ReturnType<typeof useSceneRequests>["ask"];
}

function sessionActions({ scene, setScene, engine, ask }: SessionActionsProps) {
  const withScene = <T>(operation: (active: SceneData) => Promise<EngineAnswer<T>>) =>
    scene === null
      ? Promise.resolve(sessionProblem<T>("Abra uma fatia primeiro."))
      : operation(scene);
  const update = (operation: () => Promise<EngineAnswer<SceneData>>) =>
    ask("session", operation, setScene);
  return {
    readArchive: () => withScene((active) => readArchive(engine, active)),
    save: (title: string) => update(() => withScene((active) => saveScene(engine, active, title))),
    load: (location: SceneLocation, mode: "RESUME" | "REPLAY") =>
      update(() => loadScene(engine, location, mode)),
    moveReplay: (command: Extract<SceneCommand, { kind: "next" | "seek" }>) =>
      update(() => withScene((active) => moveReplay(engine, active.location, command))),
    fork: () => update(() => withScene((active) => forkScene(engine, active))),
    continue: (draft: NextSlice) =>
      update(() => withScene((active) => continueScene(engine, active, draft))),
    restart: (seeds: SceneSetting["seeds"]) =>
      update(() => withScene((active) => restartScene(engine, active, seeds))),
  };
}

function useStaging(engine: EngineClient) {
  const [speaking, setSpeaking] = useState<string | null>(null);
  const stage = useCallback(
    async (request: TextRenderRequest | null | undefined) => {
      if (request === null || request === undefined) {
        return null;
      }
      setSpeaking(request.package.speaker.name);
      try {
        const text = await stageLine(request);
        const recorded = await engine.recordText(request.conversationId, text);
        return recorded.ok ? text : null;
      } finally {
        setSpeaking(null);
      }
    },
    [engine],
  );
  return { stage, speaking };
}

function useSceneStep({ setScene, engine, ask }: Omit<SessionActionsProps, "scene">) {
  const { stage, speaking } = useStaging(engine);
  const step = useCallback(
    async (
      input: EngineInput | null,
      reference?: PlayerLineReference,
    ): Promise<SceneView | null> => {
      const update = await ask(
        "step",
        () =>
          reference === undefined ? engine.stepScene(input) : engine.stepScene(input, reference),
        async (value) => {
          const text = await stage(value.staging);
          setScene((current) => (current === null ? null : updated(current, value, text)));
        },
      );
      return update?.view ?? null;
    },
    [ask, engine, stage, setScene],
  );
  return { step, speaking };
}

/** Opens and advances the scene through the worker, keeping its presentation on screen. */
export function useSceneRun(engine: EngineClient) {
  const [scene, setScene] = useState<SceneData | null>(null);
  const { ask, busy, failure } = useSceneRequests();
  const start = async (
    setup: SceneSetup,
    review: SetupReview,
    options?: SceneLaunchOptions,
  ): Promise<boolean> => {
    const opened = await ask(
      "start",
      () => engine.startScene(setup, options),
      (value) => {
        setScene(freshScene(value, setup, review, options));
      },
    );
    return opened !== null;
  };
  const playback = useSceneStep({ setScene, engine, ask });
  const inspect = useCallback(
    () => commandResult(engine, { kind: "inspect" }, "inspection"),
    [engine],
  );
  const sessions = sessionActions({ scene, setScene, engine, ask });
  const setEvaluation = (evaluation: Evaluation) => {
    setScene((active) => (active === null ? null : { ...active, evaluation }));
  };
  const recordPlayerLine = (reading: RecordPlayerLine) => engine.recordPlayerLine(reading);
  return {
    scene,
    start,
    ...playback,
    recordPlayerLine,
    busy,
    failure,
    inspect,
    sessions,
    setEvaluation,
  };
}

/** The live scene and the requests that advance it. */
export type SceneRun = ReturnType<typeof useSceneRun>;
