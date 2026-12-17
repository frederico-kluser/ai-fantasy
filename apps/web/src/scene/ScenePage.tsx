import type { JSX } from "react";

import { PRESETS } from "../engine/presets.ts";
import type { Problem } from "../engine/protocol.ts";
import type { SceneView } from "../engine/scene-protocol.ts";
import { useFocus } from "../playground/fields.tsx";
import { nameIn } from "../playground/labels.ts";
import { ActMenu } from "./ActMenu.tsx";
import { PlayerInput, SceneColumns } from "./player-input/PlayerInput.tsx";
import { SceneControls } from "./SceneControls.tsx";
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

function SceneBody({
  scene,
  run,
}: {
  readonly scene: SceneData;
  readonly run: SceneRun;
}): JSX.Element {
  const { view, grid } = scene;
  const nameOf = nameReader(scene.cast);
  const context = view.playerInput;
  const menu = view.menu;
  if (context !== undefined && menu !== null) {
    const { generation, step } = context.point;
    return (
      <PlayerInput
        key={`${String(generation)}:${String(step)}`}
        scene={scene}
        run={run}
        menu={menu}
        context={context}
        nameOf={nameOf}
      />
    );
  }
  return (
    <>
      <SceneColumns scene={scene} nameOf={nameOf} />
      {menu === null ? null : (
        <ActMenu
          view={view}
          menu={menu}
          grid={grid}
          nameOf={nameOf}
          busy={run.busy}
          onAct={(act) => void run.step({ kind: "PLAYER_ACT", act })}
        />
      )}
    </>
  );
}

function LiveScene({
  scene,
  run,
}: {
  readonly scene: SceneData;
  readonly run: SceneRun;
}): JSX.Element {
  const { view, setup } = scene;
  return (
    <>
      <div className="scene-header">
        <p>
          {nameIn(PRESETS.places, setup.place)} · {nameIn(PRESETS.weathers, setup.weather)}
        </p>
        <p>Tempo simulado {elapsedAt(view.tick)}</p>
      </div>
      <SceneControls view={view} busy={run.busy} step={run.step} />
      <p className="scene-status" role="status">
        {statusOf(view, run.busy)}
      </p>
      {run.failure?.kind === "step" ? <StepProblems problems={run.failure.problems} /> : null}
      <SceneBody scene={scene} run={run} />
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
