/** The scene kept in the app across routes (overview §6.2). */
import type { EngineInput } from "@ai-fantasy/engine";
import { useCallback, useRef, useState } from "react";

import type { EngineAnswer, EngineClient } from "../engine/client.ts";
import type { PlayerLineReference, RecordPlayerLine } from "../engine/player-line-protocol.ts";
import type { Problem, SetupReview } from "../engine/protocol.ts";
import type { SceneLaunchOptions } from "../engine/scene-launch-options.ts";
import type { SceneStart, SceneUpdate, SceneView } from "../engine/scene-protocol.ts";
import type { SceneSetup } from "../playground/setup.ts";
import { nameReader, presentEvent, type TranscriptEntry } from "./transcript.ts";

/** A scene's current projection and its accumulated presentation. */
export interface SceneData extends SceneStart {
  readonly setup: SceneSetup;
  readonly premise?: string | undefined;
  readonly cast: SetupReview["characters"];
  readonly transcript: readonly TranscriptEntry[];
}

function updated(scene: SceneData, update: SceneUpdate): SceneData {
  const nameOf = nameReader(scene.cast);
  const entries = update.events.map((event) => presentEvent(event, nameOf, update.playerLine));
  return { ...scene, view: update.view, transcript: [...scene.transcript, ...entries] };
}

function openedScene(
  opened: SceneStart,
  setup: SceneSetup,
  review: SetupReview,
  options?: SceneLaunchOptions,
): SceneData {
  return { ...opened, setup, premise: options?.premise, cast: review.characters, transcript: [] };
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
      accept: (value: T) => void,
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
        accept(answer.value);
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
        setScene(openedScene(value, setup, review, options));
      },
    );
    return opened !== null;
  };
  const step = useCallback(
    async (
      input: EngineInput | null,
      reference?: PlayerLineReference,
    ): Promise<SceneView | null> => {
      const update = await ask(
        "step",
        () =>
          reference === undefined ? engine.stepScene(input) : engine.stepScene(input, reference),
        (value) => {
          setScene((current) => (current === null ? null : updated(current, value)));
        },
      );
      return update?.view ?? null;
    },
    [ask, engine],
  );
  const recordPlayerLine = (reading: RecordPlayerLine) => engine.recordPlayerLine(reading);
  return { scene, start, step, recordPlayerLine, busy, failure };
}

/** The live scene and the requests that advance it. */
export type SceneRun = ReturnType<typeof useSceneRun>;
