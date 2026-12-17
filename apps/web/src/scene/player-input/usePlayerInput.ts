import { ok, type ActLabel } from "@ai-fantasy/engine";
import { useEffect, useRef, useState } from "react";

import {
  directCandidate,
  type PlayerInputContext,
  type PlayerLineReference,
  type PlayerLineResponse,
} from "../../engine/player-line-protocol.ts";
import type { PlayerMenu } from "../../engine/scene-protocol.ts";
import type { SceneData, SceneRun } from "../useSceneRun.ts";
import { playerLineRequest, readPlayerLineInBrowser } from "./client.ts";

/** The live player decision and the view it belongs to. */
export interface PlayerInputProps {
  readonly scene: SceneData;
  readonly run: SceneRun;
  readonly menu: PlayerMenu;
  readonly context: PlayerInputContext;
}

interface Selection {
  readonly response: PlayerLineResponse;
  readonly reference: PlayerLineReference;
}

async function readAndRecord(
  { context, menu, run, scene }: PlayerInputProps,
  line: string,
  signal: AbortSignal,
) {
  const response = await readPlayerLineInBrowser(
    playerLineRequest(line, scene, menu, context),
    signal,
  );
  if (signal.aborted) {
    return null;
  }
  const recorded = await run.recordPlayerLine({ point: context.point, line, response });
  return recorded.ok ? ok({ response, reference: recorded.value }) : recorded;
}

function useLineRequest(props: PlayerInputProps, accept: (selection: Selection) => void) {
  const [pending, setPending] = useState(false);
  const [problem, setProblem] = useState("");
  const inFlight = useRef<AbortController | null>(null);
  useEffect(
    () => () => {
      inFlight.current?.abort();
      inFlight.current = null;
    },
    [],
  );

  const submit = async (line: string) => {
    if (inFlight.current !== null) {
      return;
    }
    if (line.trim() === "") {
      setProblem("Digite sua fala.");
      return;
    }
    const controller = new AbortController();
    inFlight.current = controller;
    setPending(true);
    setProblem("");
    const recorded = await readAndRecord(props, line, controller.signal);
    if (inFlight.current !== controller || recorded === null) {
      return;
    }
    inFlight.current = null;
    setPending(false);
    if (!recorded.ok) {
      setProblem(recorded.error.problems[0]?.message ?? "A leitura não pôde ser registrada.");
      return;
    }
    accept(recorded.value);
  };
  return { pending, problem, submit };
}

function useReadingDecision(run: SceneRun) {
  const [selection, setSelection] = useState<Selection | null>(null);
  const [menuOpen, setMenuOpen] = useState(false);
  const [destination, setDestination] = useState<number | null>(null);
  const apply = async (act: ActLabel | null, reference = selection?.reference) => {
    if (act === null) {
      return;
    }
    const updated = await run.step({ kind: "PLAYER_ACT", act }, reference);
    if (updated === null) {
      setMenuOpen(true);
    }
  };
  const accept = (received: Selection) => {
    setSelection(received);
    if (received.response.outcome === "MENU") {
      setMenuOpen(true);
      return;
    }
    const candidate = directCandidate(received.response.reading);
    if (candidate !== null) {
      void apply(candidate, received.reference);
    }
  };
  const reset = () => {
    setSelection(null);
    setMenuOpen(false);
    setDestination(null);
  };
  return { selection, menuOpen, destination, setDestination, setMenuOpen, apply, accept, reset };
}

/** Keeps a free-text reading, its confirmation and the act menu at one player decision. */
export function usePlayerInput(props: PlayerInputProps) {
  const [line, setLine] = useState("");
  const decision = useReadingDecision(props.run);
  const request = useLineRequest(props, decision.accept);
  const send = () => {
    decision.reset();
    void request.submit(line);
  };
  return { ...decision, ...request, line, setLine, send, busy: props.run.busy || request.pending };
}
