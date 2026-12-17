import { MAX_PLAYER_LINE_LENGTH } from "@ai-fantasy/ai";
import { cellPos, type Grid } from "@ai-fantasy/engine";
import type { JSX } from "react";

import { directCandidate, type PlayerLineReading } from "../../engine/player-line-protocol.ts";
import { ActMenu } from "../ActMenu.tsx";
import { SceneGrid } from "../SceneGrid.tsx";
import { SceneTranscript } from "../SceneTranscript.tsx";
import type { NameOf } from "../transcript.ts";
import type { SceneData } from "../useSceneRun.ts";
import { confirmedAct, readingLabel } from "./confirmation.ts";
import { usePlayerInput, type PlayerInputProps } from "./usePlayerInput.ts";

type Input = ReturnType<typeof usePlayerInput>;

/** The map beside the transcript, with optional cell selection for a pending move. */
export function SceneColumns({
  scene,
  nameOf,
  onCell,
  destination,
}: {
  readonly scene: SceneData;
  readonly nameOf: NameOf;
  readonly onCell?: ((cell: number) => void) | undefined;
  readonly destination?: number | null | undefined;
}): JSX.Element {
  return (
    <div className="scene-columns">
      <SceneGrid
        grid={scene.grid}
        characters={scene.view.characters}
        nameOf={nameOf}
        onCell={onCell}
        destination={destination}
      />
      <SceneTranscript lines={scene.transcript} />
    </div>
  );
}

function LineForm({ input }: { readonly input: Input }): JSX.Element {
  return (
    <form
      className="player-line-form"
      onSubmit={(event) => {
        event.preventDefault();
        input.send();
      }}
    >
      <label className="field">
        Sua fala
        <textarea
          rows={2}
          required
          maxLength={MAX_PLAYER_LINE_LENGTH}
          value={input.line}
          disabled={input.busy}
          onChange={(event) => {
            input.setLine(event.currentTarget.value);
          }}
        />
      </label>
      <button type="submit" disabled={input.busy}>
        Enviar fala
      </button>
      {!input.menuOpen && input.selection === null ? (
        <button
          type="button"
          disabled={input.busy}
          onClick={() => {
            input.setMenuOpen(true);
          }}
        >
          Usar menu de atos
        </button>
      ) : null}
    </form>
  );
}

function destinationLabel(grid: Grid, destination: number | null): string {
  if (destination === null) {
    return "Escolha o destino no mapa.";
  }
  const { x, y } = cellPos(grid, destination);
  return `Destino (${String(x)}, ${String(y)})`;
}

function Confirmation({
  input,
  reading,
  nameOf,
  grid,
}: {
  readonly input: Input;
  readonly reading: PlayerLineReading;
  readonly nameOf: NameOf;
  readonly grid: Grid;
}): JSX.Element {
  const label = confirmedAct(reading, input.destination);
  return (
    <section aria-label="Confirmação da fala" className="player-line-confirmation">
      <p>
        <strong>Entendido como</strong> {readingLabel(reading, nameOf)}
      </p>
      {reading.gaps.includes("DESTINATION") ? (
        <p aria-live="polite">{destinationLabel(grid, input.destination)}</p>
      ) : null}
      {reading.gaps.includes("TOPIC") ? <p>Escolha o tópico no menu.</p> : null}
      <button
        type="button"
        disabled={input.busy || label === null}
        onClick={() => void input.apply(label)}
      >
        Confirmar fala
      </button>
      <button
        type="button"
        disabled={input.busy}
        onClick={() => {
          input.setMenuOpen(true);
        }}
      >
        Corrigir no menu
      </button>
    </section>
  );
}

function ReadingFeedback({
  input,
  nameOf,
  grid,
}: {
  readonly input: Input;
  readonly nameOf: NameOf;
  readonly grid: Grid;
}): JSX.Element | null {
  if (input.pending) {
    return <p aria-live="polite">O SOM está lendo sua fala…</p>;
  }
  if (input.problem !== "") {
    return (
      <p role="alert" className="problems">
        {input.problem}
      </p>
    );
  }
  const response = input.selection?.response;
  if (response?.outcome === "MENU") {
    return (
      <p role="alert" className="problems">
        {response.message}
      </p>
    );
  }
  if (response === undefined || directCandidate(response.reading) !== null || input.menuOpen) {
    return null;
  }
  return <Confirmation input={input} reading={response.reading} nameOf={nameOf} grid={grid} />;
}

type PlayerProps = PlayerInputProps & { readonly nameOf: NameOf };

function EditActMenu({
  input,
  scene,
  menu,
  nameOf,
}: Pick<PlayerProps, "scene" | "menu" | "nameOf"> & { readonly input: Input }): JSX.Element | null {
  if (!input.menuOpen) {
    return null;
  }
  const response = input.selection?.response;
  const reading = response?.outcome === "READ" ? response.reading : null;
  const initial =
    reading === null ? null : (confirmedAct(reading, input.destination) ?? reading.candidate);
  return (
    <ActMenu
      key={input.selection?.reference.readingId ?? "manual"}
      view={scene.view}
      grid={scene.grid}
      menu={menu}
      nameOf={nameOf}
      busy={input.busy}
      initialAct={initial}
      onAct={(act) => void input.apply(act)}
    />
  );
}

/** Shows free-text input for one decision and reuses the act menu for edits or failures. */
export function PlayerInput(props: PlayerProps): JSX.Element {
  const input = usePlayerInput(props);
  const response = input.selection?.response;
  const choosingCell =
    response?.outcome === "READ" &&
    response.reading.gaps.includes("DESTINATION") &&
    !input.menuOpen &&
    !input.busy;
  return (
    <>
      <SceneColumns
        scene={props.scene}
        nameOf={props.nameOf}
        onCell={choosingCell ? input.setDestination : undefined}
        destination={input.destination}
      />
      <LineForm input={input} />
      <ReadingFeedback input={input} nameOf={props.nameOf} grid={props.scene.grid} />
      <EditActMenu input={input} scene={props.scene} menu={props.menu} nameOf={props.nameOf} />
    </>
  );
}
