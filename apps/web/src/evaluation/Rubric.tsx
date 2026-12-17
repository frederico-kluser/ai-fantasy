/** Forms for the spoken-line and slice rubrics (evaluation §3). */
import type { JSX, SubmitEvent } from "react";

import type { TranscriptEntry } from "../scene/transcript.ts";
import {
  lineRatingSchema,
  sceneRatingSchema,
  type LineRating,
  type SceneRating,
} from "./ratings.ts";

const SCORES = [1, 2, 3, 4, 5] as const;

function Score({
  name,
  label,
  value,
}: {
  readonly name: string;
  readonly label: string;
  readonly value: number | undefined;
}): JSX.Element {
  return (
    <label className="field">
      {label}
      <select name={name} defaultValue={value ?? ""} required>
        <option value="">Escolha uma nota</option>
        {SCORES.map((score) => (
          <option key={score} value={score}>
            {score}
          </option>
        ))}
      </select>
    </label>
  );
}

function Choice({
  name,
  label,
  value,
}: {
  readonly name: string;
  readonly label: string;
  readonly value: boolean | undefined;
}): JSX.Element {
  return (
    <label className="field">
      {label}
      <select name={name} defaultValue={value === undefined ? "" : String(value)} required>
        <option value="">Escolha uma resposta</option>
        <option value="true">Sim</option>
        <option value="false">Não</option>
      </select>
    </label>
  );
}

interface LineRubricProps {
  readonly line: Pick<TranscriptEntry, "id" | "speaker" | "fala">;
  readonly rating: LineRating | undefined;
  readonly onRate: (value: LineRating) => void;
}

function answerOf(value: FormDataEntryValue | null): boolean | null {
  return value === "true" ? true : value === "false" ? false : null;
}

function readLine(form: HTMLFormElement, id: string) {
  const data = new FormData(form);
  return lineRatingSchema.safeParse({
    id,
    natural: Number(data.get("natural")),
    human: Number(data.get("human")),
    coherent: answerOf(data.get("coherent")),
    invented: answerOf(data.get("invented")),
    comment: data.get("comment"),
  });
}

/** Rates the selected spoken line without showing engine traces. */
export function LineRubric({ line, rating, onRate }: LineRubricProps): JSX.Element {
  const submit = (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault();
    const result = readLine(event.currentTarget, line.id);
    if (result.success) onRate(result.data);
  };
  return (
    <form onSubmit={submit}>
      <fieldset>
        <legend>Avaliar fala</legend>
        <blockquote>
          <strong>{line.speaker}</strong> {line.fala}
        </blockquote>
        <Score name="natural" label="Soa natural?" value={rating?.natural} />
        <Score name="human" label="Parece gente?" value={rating?.human} />
        <Choice
          name="coherent"
          label="Combina com o personagem e a cena?"
          value={rating?.coherent}
        />
        <Choice
          name="invented"
          label="Cita um fato inventado ou desconhecido?"
          value={rating?.invented}
        />
        <label className="field">
          Comentário opcional
          <textarea name="comment" rows={2} defaultValue={rating?.comment ?? ""} />
        </label>
        <button type="submit">Registrar notas da fala</button>
      </fieldset>
    </form>
  );
}

interface SceneRubricProps {
  readonly rating: SceneRating | null;
  readonly onRate: (value: SceneRating) => void;
}

/** Rates the completed slice. */
export function SceneRubric({ rating, onRate }: SceneRubricProps): JSX.Element {
  const submit = (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault();
    const fields = new FormData(event.currentTarget);
    const result = sceneRatingSchema.safeParse({
      interest: Number(fields.get("interest")),
      consequences: Number(fields.get("consequences")),
    });
    if (result.success) onRate(result.data);
  };
  return (
    <form onSubmit={submit}>
      <fieldset>
        <legend>Avaliar cena</legend>
        <Score name="interest" label="A cena foi interessante?" value={rating?.interest} />
        <Score
          name="consequences"
          label="As consequências fizeram sentido?"
          value={rating?.consequences}
        />
        <button type="submit">Registrar notas da cena</button>
      </fieldset>
    </form>
  );
}
