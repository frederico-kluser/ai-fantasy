/** Rates the active slice and sends the result through its usual save action. */
import { useState, type JSX } from "react";

import type { TranscriptEntry } from "../scene/transcript.ts";
import type { SceneData, SceneRun } from "../scene/useSceneRun.ts";
import { blankRatings, spokenLines, type Evaluation, type LineRating } from "./ratings.ts";
import { LineRubric, SceneRubric } from "./Rubric.tsx";

function Lines({
  scene,
  ratings,
  onRate,
}: {
  readonly scene: SceneData;
  readonly ratings: Evaluation;
  readonly onRate: (rating: LineRating) => void;
}): JSX.Element {
  const [selected, setSelected] = useState("");
  const spoken = spokenLines(scene.transcript);
  const rated = new Set(ratings.lines.map(({ id }) => id));
  const line =
    spoken.find(({ id }) => id === selected) ??
    spoken.find(({ id }) => !rated.has(id)) ??
    spoken[0];
  if (line === undefined) return <p>A fatia ainda não tem falas para avaliar.</p>;
  return (
    <>
      <LinePicker selected={line.id} spoken={spoken} rated={rated} onSelect={setSelected} />
      <LineRubric
        key={line.id}
        line={line}
        rating={ratings.lines.find(({ id }) => id === line.id)}
        onRate={(rating) => {
          onRate(rating);
          setSelected("");
        }}
      />
    </>
  );
}

function LinePicker({
  selected,
  spoken,
  rated,
  onSelect,
}: {
  readonly selected: string;
  readonly spoken: readonly TranscriptEntry[];
  readonly rated: ReadonlySet<string>;
  readonly onSelect: (id: string) => void;
}): JSX.Element {
  return (
    <label className="field">
      Fala a avaliar
      <select
        value={selected}
        onChange={(event) => {
          onSelect(event.currentTarget.value);
        }}
      >
        {spoken.map((item, index) => (
          <option key={item.id} value={item.id}>
            {index + 1} · {item.speaker} {rated.has(item.id) ? "· avaliada" : ""}
          </option>
        ))}
      </select>
    </label>
  );
}

interface Props {
  readonly run: SceneRun;
  readonly scene: SceneData;
  readonly onSaved: () => void;
}

type SaveStatus = "idle" | "saved" | "failed";

function useRatingActions({ run, scene, onSaved }: Props) {
  const [status, setStatus] = useState<SaveStatus>("idle");
  const ratings = scene.evaluation ?? blankRatings();
  const update = (next: Evaluation) => {
    run.setEvaluation(next);
    setStatus("idle");
  };
  const recordLine = (rating: LineRating) => {
    const lines = [...ratings.lines.filter(({ id }) => id !== rating.id), rating];
    update({ ...ratings, lines });
  };
  const save = async () => {
    const stored = await run.sessions.save(scene.location.title);
    setStatus(stored === null ? "failed" : "saved");
    if (stored !== null) onSaved();
  };
  return { ratings, update, recordLine, save, status };
}

function SaveFeedback({
  status,
  failure,
}: {
  readonly status: SaveStatus;
  readonly failure: SceneRun["failure"];
}): JSX.Element | null {
  if (status === "saved") return <p role="status">Avaliação salva.</p>;
  if (status === "idle") return null;
  const problem = failure?.problems[0]?.message ?? "A avaliação não pôde ser gravada.";
  return <p role="alert">Erro: {problem} — Solução: confira o servidor local e tente novamente.</p>;
}

/** The current notes and the blind-mode control, with a save action for the slice. */
export function SceneRatings(props: Props): JSX.Element {
  const { run, scene } = props;
  const { ratings, update, recordLine, save, status } = useRatingActions(props);
  if (scene.lastStep !== null) return <p>Carregue a fatia em Sessões para registrar notas.</p>;
  return (
    <section aria-labelledby="rubric-heading">
      <h3 id="rubric-heading">Rubrica</h3>
      <fieldset className="rubric-controls" aria-labelledby="rubric-heading" disabled={run.busy}>
        <label className="lock">
          <input
            type="checkbox"
            checked={ratings.blind}
            onChange={(event) => {
              update({ ...ratings, blind: event.currentTarget.checked });
            }}
          />
          Modo cego
        </label>
        <Lines scene={scene} ratings={ratings} onRate={recordLine} />
        {scene.view.ended === null ? (
          <p>As notas da cena ficam disponíveis ao encerrar a fatia.</p>
        ) : (
          <SceneRubric
            rating={ratings.scene}
            onRate={(value) => {
              update({ ...ratings, scene: value });
            }}
          />
        )}
        <button type="button" onClick={() => void save()}>
          Salvar avaliação
        </button>
      </fieldset>
      <SaveFeedback status={status} failure={run.failure} />
    </section>
  );
}
