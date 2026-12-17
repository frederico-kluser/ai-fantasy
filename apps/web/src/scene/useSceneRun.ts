/** The scene kept in the app across routes (overview §6.2). */
import type { TextRenderRecord, TextRenderRequest } from "@ai-fantasy/ai";
import type { EngineInput } from "@ai-fantasy/engine";
import { useCallback, useRef, useState } from "react";

import type { EngineAnswer, EngineClient } from "../engine/client.ts";
import type { Problem, SetupReview } from "../engine/protocol.ts";
import type { SceneLaunchOptions } from "../engine/scene-launch-options.ts";
import type { SceneStart, SceneUpdate, SceneView } from "../engine/scene-protocol.ts";
import type { SceneSetup } from "../playground/setup.ts";
import { stageLine } from "./staging/client.ts";
import { nameReader, presentEvent, type TranscriptEntry } from "./transcript.ts";

/** A scene's current projection and its accumulated presentation. */
export interface SceneData extends SceneStart {
  readonly setup: SceneSetup;
  readonly premise?: string | undefined;
  readonly cast: SetupReview["characters"];
  readonly transcript: readonly TranscriptEntry[];
  readonly budgetExceeded: boolean;
}

function openedScene(
  opening: SceneStart,
  setup: SceneSetup,
  cast: SceneData["cast"],
  premise?: string,
): SceneData {
  return { ...opening, setup, premise, cast, transcript: [], budgetExceeded: false };
}

function updated(scene: SceneData, update: SceneUpdate, text: TextRenderRecord | null): SceneData {
  const nameOf = nameReader(scene.cast);
  const entries = update.events.map((event) =>
    presentEvent(
      event,
      nameOf,
      event.kind === "ActResolved" && event.fact === text?.fact ? text.line : undefined,
    ),
  );
  return {
    ...scene,
    view: update.view,
    transcript: [...scene.transcript, ...entries],
    budgetExceeded: scene.budgetExceeded || text?.budgetExceeded === true,
  };
}

type RequestKind = "start" | "step";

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
        await engine.recordText(request.conversationId, text);
        return text;
      } finally {
        setSpeaking(null);
      }
    },
    [engine],
  );
  return { stage, speaking };
}

/** Opens and advances the scene through the worker, keeping its presentation on screen. */
export function useSceneRun(engine: EngineClient) {
  const [scene, setScene] = useState<SceneData | null>(null);
  const { ask, busy, failure } = useSceneRequests();
  const { stage, speaking } = useStaging(engine);
  const start = async (
    setup: SceneSetup,
    review: SetupReview,
    options?: SceneLaunchOptions,
  ): Promise<boolean> => {
    const opened = await ask(
      "start",
      () => engine.startScene(setup, options),
      (value) => {
        setScene(openedScene(value, setup, review.characters, options?.premise));
      },
    );
    return opened !== null;
  };
  const step = useCallback(
    async (input: EngineInput | null): Promise<SceneView | null> => {
      const update = await ask(
        "step",
        () => engine.stepScene(input),
        async (value) => {
          const text = await stage(value.staging);
          setScene((current) => (current === null ? null : updated(current, value, text)));
        },
      );
      return update?.view ?? null;
    },
    [ask, engine, stage],
  );
  return { scene, start, step, busy, failure, speaking };
}

/** The live scene and the requests that advance it. */
export type SceneRun = ReturnType<typeof useSceneRun>;
