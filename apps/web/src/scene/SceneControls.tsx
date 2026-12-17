/** The controls drive one registered engine input at a time (overview §6.2). */
import { useEffect, useState, type JSX } from "react";

import type { SceneView } from "../engine/scene-protocol.ts";
import { picker, SelectField } from "../playground/fields.tsx";
import type { SceneRun } from "./useSceneRun.ts";

const SPEEDS = ["slow", "normal", "fast"] as const;
const SPEED_OPTIONS = [
  { value: "slow", label: "Lenta" },
  { value: "normal", label: "Normal" },
  { value: "fast", label: "Rápida" },
];
const DELAYS = { slow: 1600, normal: 700, fast: 120 } as const;
const MODES = ["MANUAL", "AUTO"] as const;
const MODE_OPTIONS = [
  { value: "MANUAL", label: "Manual" },
  { value: "AUTO", label: "Pelo motor" },
];

interface Props {
  readonly view: SceneView;
  readonly busy: boolean;
  readonly step: SceneRun["step"];
}

function canAdvance(view: SceneView, busy: boolean): boolean {
  return !busy && view.ended === null && view.player?.awaiting !== true;
}

function usePlayback({ view, busy, step }: Props) {
  const [speed, setSpeed] = useState<(typeof SPEEDS)[number]>("normal");
  const [playing, setPlaying] = useState(false);
  useEffect(() => {
    if (!playing || !canAdvance(view, busy)) {
      return;
    }
    const timer = window.setTimeout(() => {
      void step(null).then((view) => {
        if (view === null || view.ended !== null || view.player?.awaiting === true) {
          setPlaying(false);
        }
      });
    }, DELAYS[speed]);
    return () => {
      window.clearTimeout(timer);
    };
  }, [view, busy, playing, speed, step]);
  return { speed, setSpeed, playing, setPlaying };
}

interface PlayerProps {
  readonly player: NonNullable<SceneView["player"]>;
  readonly disabled: boolean;
  readonly step: SceneRun["step"];
  readonly pause: () => void;
}

function PlayerControls({ player, disabled, step, pause }: PlayerProps): JSX.Element {
  return (
    <fieldset disabled={disabled}>
      <legend>Controle do personagem</legend>
      <SelectField
        label="Modo de controle"
        value={player.mode}
        options={MODE_OPTIONS}
        onChange={picker(MODES, (mode) => {
          pause();
          void step({ kind: "SET_CONTROL", characterId: player.id, mode });
        })}
      />
      <button
        type="button"
        disabled={player.mode !== "MANUAL" || player.awaiting || player.leaving}
        onClick={() => {
          pause();
          void step({ kind: "TAKE_TURN", characterId: player.id });
        }}
      >
        Tomar a vez
      </button>
    </fieldset>
  );
}

/** Step, autoplay and control of the player's character. */
export function SceneControls({ view, busy, step }: Props): JSX.Element {
  const ended = view.ended !== null;
  const enabled = canAdvance(view, busy);
  const { speed, setSpeed, playing, setPlaying } = usePlayback({ view, busy, step });
  return (
    <div className="scene-controls">
      <fieldset>
        <legend>Ritmo da conversa</legend>
        <SelectField
          label="Velocidade"
          value={speed}
          options={SPEED_OPTIONS}
          onChange={picker(SPEEDS, setSpeed)}
        />
        <button type="button" disabled={!enabled || playing} onClick={() => void step(null)}>
          Dar um passo
        </button>
        <button
          type="button"
          disabled={!enabled || playing}
          onClick={() => {
            setPlaying(true);
          }}
        >
          Reproduzir automaticamente
        </button>
        <button
          type="button"
          disabled={!playing}
          onClick={() => {
            setPlaying(false);
          }}
        >
          Pausar
        </button>
      </fieldset>
      {view.player === null ? null : (
        <PlayerControls
          player={view.player}
          disabled={busy || ended}
          step={step}
          pause={() => {
            setPlaying(false);
          }}
        />
      )}
    </div>
  );
}
