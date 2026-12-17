import { premiseRequestSchema, type PremiseRequest, type PremiseResponse } from "@ai-fantasy/ai";
import { useEffect, useId, useRef, useState, type JSX } from "react";

import { requestPremise } from "./client.ts";

interface Props {
  readonly castSeed: number;
  readonly initial: PremiseRequest | undefined;
  readonly busy: boolean;
  readonly unavailable: boolean;
  readonly onBusy: (pending: boolean) => void;
  readonly onRead: (input: PremiseRequest, response: PremiseResponse) => void;
}

function useRead({ castSeed, onBusy, onRead }: Props) {
  const flight = useRef<AbortController | null>(null);
  const [problem, setProblem] = useState("");
  useEffect(() => () => flight.current?.abort(), []);

  const read = async (premise: string, rows: string) => {
    if (flight.current !== null) {
      return;
    }
    const characterLines = rows
      .split("\n")
      .map((line) => line.trim())
      .filter(Boolean);
    const parsed = premiseRequestSchema.safeParse({ premise, characterLines, castSeed });
    if (!parsed.success) {
      setProblem("Digite uma premissa e até oito linhas de personagem.");
      return;
    }
    const controller = new AbortController();
    flight.current = controller;
    setProblem("");
    onBusy(true);
    const result = await requestPremise(parsed.data, controller.signal);
    if (controller.signal.aborted) {
      return;
    }
    flight.current = null;
    onBusy(false);
    if (!result.ok) {
      setProblem(result.error);
      return;
    }
    onRead(parsed.data, result.value);
    if (result.value.outcome === "MANUAL") {
      setProblem(result.value.message);
    }
  };
  return { read, problem };
}

interface FieldProps {
  readonly id: string;
  readonly label: string;
  readonly value: string;
  readonly locked: boolean;
  readonly change: (value: string) => void;
  readonly hint?: string;
  readonly required?: boolean;
}

function Field({ id, label, value, locked, change, hint, required }: FieldProps): JSX.Element {
  const hintId = hint === undefined ? undefined : `${id}-hint`;
  return (
    <div className="field">
      <label htmlFor={id}>{label}</label>
      <textarea
        id={id}
        rows={3}
        value={value}
        required={required}
        disabled={locked}
        aria-describedby={hintId}
        onChange={(event) => {
          change(event.currentTarget.value);
        }}
      />
      {hint === undefined ? null : <small id={hintId}>{hint}</small>}
    </div>
  );
}

function ReadStatus({
  busy,
  problem,
}: {
  readonly busy: boolean;
  readonly problem: string;
}): JSX.Element {
  return (
    <>
      {busy ? <p role="status">O SOM está lendo a premissa…</p> : null}
      {problem === "" ? null : (
        <p className="problems" role="alert">
          {problem}
        </p>
      )}
    </>
  );
}

/** Asks the SOM for a draft of the scene from the user's premise and optional character lines. */
export function PremiseForm(props: Props): JSX.Element {
  const ids = useId();
  const [premise, setPremise] = useState(props.initial?.premise ?? "");
  const [characters, setCharacters] = useState(props.initial?.characterLines.join("\n") ?? "");
  const { read, problem } = useRead(props);
  const locked = props.busy || props.unavailable;
  return (
    <section className="premise" aria-labelledby={`${ids}-heading`}>
      <h2 id={`${ids}-heading`}>Playground por premissa</h2>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void read(premise, characters);
        }}
      >
        <Field
          id={`${ids}-premise`}
          label="Premissa"
          value={premise}
          required
          locked={locked}
          change={setPremise}
        />
        <Field
          id={`${ids}-cast`}
          label="Linhas de personagem"
          value={characters}
          locked={locked}
          change={setCharacters}
          hint="Opcional, até oito linhas. Use “Nome: descrição” ou “Eu sou Nome: descrição”."
        />
        <button type="submit" disabled={locked}>
          Montar ficha pela premissa
        </button>
        <ReadStatus busy={props.busy} problem={problem} />
      </form>
    </section>
  );
}
