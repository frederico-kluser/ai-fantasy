import type { JSX } from "react";

import { PRESETS } from "../engine/presets.ts";
import type { Problem } from "../engine/protocol.ts";
import type { SceneView } from "../engine/scene-protocol.ts";
import { useFocus } from "../playground/fields.tsx";
import { nameIn } from "../playground/labels.ts";
import { ActMenu } from "./ActMenu.tsx";
import { SceneControls } from "./SceneControls.tsx";
import { SceneGrid } from "./SceneGrid.tsx";
import { SceneTranscript } from "./SceneTranscript.tsx";
import { elapsedAt, nameReader } from "./transcript.ts";
import type { SceneData, SceneRun } from "./useSceneRun.ts";

function statusOf(view: SceneView, busy: boolean): string {
  if (view.ended === "ALONE") {
    return view.characters.length === 0
      ? "Fatia encerrada. Todos saíram da cena."
      : "Fatia encerrada. Restou um personagem na cena.";
  }
  if (view.ended === "SILENCE") {
    return "Fatia encerrada pelo silêncio.";
  }
  if (busy) {
    return "O motor está resolvendo o próximo ato…";
  }
  return view.player?.awaiting === true ? "A cena espera sua ação." : "";
}

function StepProblems({ problems }: { readonly problems: readonly Problem[] }): JSX.Element | null {
  return problems.length === 0 ? null : (
    <p className="problems" role="alert">
      Erro: {problems.map(({ message }) => message).join(" ")} — Solução: revise a entrada da cena.
    </p>
  );
}

function SceneStatus({
  scene,
  run,
}: {
  readonly scene: SceneData;
  readonly run: SceneRun;
}): JSX.Element {
  return (
    <p className="scene-status" role="status">
      {run.speaking === null ? statusOf(scene.view, run.busy) : `${run.speaking} vai falar…`}
      {scene.budgetExceeded
        ? " A conversa atingiu o teto de custo. As próximas falas serão prontas."
        : null}
    </p>
  );
}

function LiveScene({
  scene,
  run,
}: {
  readonly scene: SceneData;
  readonly run: SceneRun;
}): JSX.Element {
  const { view, grid, setup } = scene;
  const nameOf = nameReader(scene.cast);
  return (
    <>
      <div className="scene-header">
        <p>
          {nameIn(PRESETS.places, setup.place)} · {nameIn(PRESETS.weathers, setup.weather)}
        </p>
        <p>Tempo simulado {elapsedAt(view.tick)}</p>
      </div>
      <SceneControls view={view} busy={run.busy} step={run.step} />
      <SceneStatus scene={scene} run={run} />
      {run.failure?.kind === "step" ? <StepProblems problems={run.failure.problems} /> : null}
      <div className="scene-columns">
        <SceneGrid grid={grid} characters={view.characters} nameOf={nameOf} />
        <SceneTranscript lines={scene.transcript} />
      </div>
      {view.menu === null ? null : (
        <ActMenu
          view={view}
          menu={view.menu}
          grid={grid}
          nameOf={nameOf}
          busy={run.busy}
          onAct={(act) => void run.step({ kind: "PLAYER_ACT", act })}
        />
      )}
    </>
  );
}

/** The scene opened from the playground and its live controls. */
export function ScenePage({ run }: { readonly run: SceneRun }): JSX.Element {
  const { scene } = run;
  const heading = useFocus<HTMLHeadingElement>(scene?.setup, scene !== null);
  return (
    <section aria-labelledby="scene-heading">
      <h2 id="scene-heading" tabIndex={-1} ref={heading}>
        Cena
      </h2>
      {scene === null ? (
        <p>
          Monte uma ficha no <a href="#/playground">playground</a> e comece a cena.
        </p>
      ) : (
        <LiveScene scene={scene} run={run} />
      )}
    </section>
  );
}
