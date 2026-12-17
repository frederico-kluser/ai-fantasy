import { useState, type JSX } from "react";

import { PRESETS } from "../engine/presets.ts";
import type { Problem } from "../engine/protocol.ts";
import type { SceneView } from "../engine/scene-protocol.ts";
import { awaitingRubric } from "../evaluation/ratings.ts";
import { Inspector } from "../inspector/Inspector.tsx";
import { useFocus } from "../playground/fields.tsx";
import { nameIn } from "../playground/labels.ts";
import { ContinuationForm } from "../sessions/ContinuationForm.tsx";
import { ReplayControls } from "../sessions/ReplayControls.tsx";
import { TranscriptDownload } from "../sessions/TranscriptDownload.tsx";
import { ActMenu } from "./ActMenu.tsx";
import { SceneControls } from "./SceneControls.tsx";
import { PlayerInput, SceneColumns } from "./player-input/PlayerInput.tsx";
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

function Readout({ scene }: { readonly scene: SceneData }): JSX.Element {
  const { view, setup } = scene;
  return (
    <>
      <div className="scene-header">
        <p>
          {nameIn(PRESETS.places, setup.place)} · {nameIn(PRESETS.weathers, setup.weather)}
        </p>
        <p>Tempo simulado {elapsedAt(view.tick)}</p>
      </div>
      <div className="scene-position">
        <span>Fatia {scene.location.slice}</span>
        <span>Passo {view.steps}</span>
        <code aria-label="Hash do estado">{view.hash}</code>
      </div>
    </>
  );
}

type Panel = "inspect" | "continue" | null;

interface ToolProps {
  readonly scene: SceneData;
  readonly run: SceneRun;
  readonly panel: Panel;
  readonly onPanel: (panel: Panel) => void;
}

function InspectorToggle({ scene, run, panel, onPanel }: ToolProps): JSX.Element {
  const locked = awaitingRubric(scene);
  const inspecting = panel === "inspect" && !locked;
  return (
    <>
      <button
        type="button"
        disabled={locked}
        aria-expanded={inspecting}
        onClick={() => {
          onPanel(inspecting ? null : "inspect");
        }}
      >
        {inspecting ? "Fechar inspetor" : "Abrir inspetor"}
      </button>
      {locked ? <a href="#/evaluation">Registrar notas para abrir o inspetor</a> : null}
      {inspecting ? <Inspector scene={scene} run={run} /> : null}
    </>
  );
}

function SceneTools({ scene, run, panel, onPanel }: ToolProps): JSX.Element {
  return (
    <div className="scene-tools">
      <InspectorToggle scene={scene} run={run} panel={panel} onPanel={onPanel} />
      {scene.lastStep === null ? (
        <button
          type="button"
          disabled={run.busy}
          aria-expanded={panel === "continue"}
          onClick={() => {
            onPanel(panel === "continue" ? null : "continue");
          }}
        >
          Continuar campanha
        </button>
      ) : null}
      <TranscriptDownload lines={scene.transcript} />
      {panel === "continue" ? (
        <ContinuationForm
          scene={scene}
          run={run}
          onOpened={() => {
            onPanel(null);
          }}
        />
      ) : null}
    </div>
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
      {menu === null || scene.lastStep !== null ? null : (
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
  const [panel, setPanel] = useState<Panel>(null);
  const { view } = scene;
  return (
    <>
      <Readout scene={scene} />
      {scene.lastStep === null ? (
        <SceneControls key={panel ?? "live"} view={view} busy={run.busy} step={run.step} />
      ) : (
        <ReplayControls step={view.steps} last={scene.lastStep} run={run} />
      )}
      <SceneStatus scene={scene} run={run} />
      {run.failure === null ? null : <StepProblems problems={run.failure.problems} />}
      <SceneBody scene={scene} run={run} />
      <SceneTools scene={scene} run={run} panel={panel} onPanel={setPanel} />
    </>
  );
}

function SceneStatus({ scene, run }: { readonly scene: SceneData; readonly run: SceneRun }) {
  return (
    <p className="scene-status" role="status">
      {run.speaking === null ? statusOf(scene.view, run.busy) : `${run.speaking} vai falar…`}
      {scene.budgetExceeded
        ? " A conversa atingiu o teto de custo. As próximas falas serão prontas."
        : ""}
    </p>
  );
}

/** The scene opened from the playground and its live controls. */
export function ScenePage({ run }: { readonly run: SceneRun }): JSX.Element {
  const { scene } = run;
  const location = scene === null ? null : `${scene.location.campaign}/${scene.location.slice}`;
  const heading = useFocus<HTMLHeadingElement>(location, scene !== null);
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
        <LiveScene key={location} scene={scene} run={run} />
      )}
    </section>
  );
}
