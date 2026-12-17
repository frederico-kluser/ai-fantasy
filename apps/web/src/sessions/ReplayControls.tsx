import { useState, type JSX } from "react";

import { NumberField } from "../playground/fields.tsx";
import type { SceneRun } from "../scene/useSceneRun.ts";

interface Props {
  readonly step: number;
  readonly last: number;
  readonly run: SceneRun;
}

/** Navigation over recorded steps and explicit branching back to live play. */
export function ReplayControls({ step, last, run }: Props): JSX.Element {
  const [target, setTarget] = useState(step);
  return (
    <fieldset disabled={run.busy}>
      <legend>Reproduzir gravação</legend>
      <p>
        {step} de {last} passos
      </p>
      <button
        type="button"
        disabled={step === 0}
        onClick={() => void run.sessions.moveReplay({ kind: "seek", step: step - 1 })}
      >
        Voltar um passo
      </button>
      <button
        type="button"
        disabled={step === last}
        onClick={() => void run.sessions.moveReplay({ kind: "next" })}
      >
        Avançar replay
      </button>
      <NumberField label="Passo do replay" value={target} min={0} max={last} onValue={setTarget} />
      <button
        type="button"
        disabled={target === step}
        onClick={() => void run.sessions.moveReplay({ kind: "seek", step: target })}
      >
        Ir ao passo
      </button>
      <button type="button" onClick={() => void run.sessions.fork()}>
        Ramificar deste passo
      </button>
    </fieldset>
  );
}
