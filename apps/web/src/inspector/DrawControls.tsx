import { engineInputSchema } from "@ai-fantasy/engine";
import { useState, type JSX } from "react";

import { InputField, picker, SelectField } from "../playground/fields.tsx";
import type { SceneRun } from "../scene/useSceneRun.ts";
import type { Inspection } from "./schema.ts";

const MODES = ["NORMAL", "MOST_LIKELY"] as const;
const MODE_OPTIONS = [
  { value: "NORMAL", label: "Normal" },
  { value: "MOST_LIKELY", label: "Mais provável" },
];
const SELECTORS = ["PURPOSE", "SEQ"] as const;
const SELECTOR_OPTIONS = [
  { value: "PURPOSE", label: "Por finalidade" },
  { value: "SEQ", label: "Por sequência" },
];

interface Draft {
  readonly by: (typeof SELECTORS)[number];
  readonly purpose: string;
  readonly target: string;
  readonly seq: string;
  readonly outcome: string;
}

type Edit = (patch: Partial<Draft>) => void;

function numberOf(text: string): number {
  return /^\d+$/.test(text) ? Number(text) : Number.NaN;
}

function forceInput(draft: Draft) {
  const selector =
    draft.by === "SEQ"
      ? { kind: "SEQ", seq: numberOf(draft.seq) }
      : {
          kind: "PURPOSE",
          purpose: draft.purpose.trim(),
          ...(draft.target === "" ? {} : { target: numberOf(draft.target) }),
        };
  return engineInputSchema.safeParse({
    kind: "FORCE_DRAW",
    selector,
    outcome: numberOf(draft.outcome),
  });
}

function SelectorFields({
  draft,
  edit,
}: {
  readonly draft: Draft;
  readonly edit: Edit;
}): JSX.Element {
  if (draft.by === "SEQ") {
    return (
      <InputField
        label="Sequência do sorteio"
        value={draft.seq}
        onChange={(seq) => {
          edit({ seq });
        }}
      />
    );
  }
  return (
    <>
      <InputField
        label="Finalidade do sorteio"
        value={draft.purpose}
        onChange={(purpose) => {
          edit({ purpose });
        }}
      />
      <InputField
        label="Id do alvo (opcional)"
        value={draft.target}
        onChange={(target) => {
          edit({ target });
        }}
      />
    </>
  );
}

interface Props {
  readonly inspection: Inspection;
  readonly step: SceneRun["step"];
  readonly disabled: boolean;
}

function ModeField({ inspection, step }: Pick<Props, "inspection" | "step">): JSX.Element {
  return (
    <SelectField
      label="Modo de sorteio"
      value={inspection.mode}
      options={MODE_OPTIONS}
      onChange={picker(MODES, (mode) => {
        void step({ kind: "SET_DRAW_MODE", mode });
      })}
    />
  );
}

function ForceFields({
  draft,
  edit,
  next,
}: {
  readonly draft: Draft;
  readonly edit: Edit;
  readonly next: number;
}): JSX.Element {
  return (
    <>
      <SelectField
        label="Seleção do sorteio"
        value={draft.by}
        options={SELECTOR_OPTIONS}
        onChange={picker(SELECTORS, (by) => {
          edit({ by, seq: String(next) });
        })}
      />
      <SelectorFields draft={draft} edit={edit} />
      <InputField
        label="Resultado forçado"
        value={draft.outcome}
        onChange={(outcome) => {
          edit({ outcome });
        }}
      />
    </>
  );
}

/** Sends registered draw controls to the same engine step as every other input. */
export function DrawControls({ inspection, step, disabled }: Props): JSX.Element {
  const [draft, setDraft] = useState<Draft>({
    by: "PURPOSE",
    purpose: "TURN_ACTOR",
    seq: String(inspection.nextDraw),
    target: "",
    outcome: "0",
  });
  const edit: Edit = (patch) => {
    setDraft((value) => ({ ...value, ...patch }));
  };
  const forced = forceInput(draft);
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        if (forced.success && !disabled) {
          void step(forced.data);
        }
      }}
    >
      <fieldset disabled={disabled}>
        <legend>Forçar caminho</legend>
        <ModeField inspection={inspection} step={step} />
        <ForceFields draft={draft} edit={edit} next={inspection.nextDraw} />
        <button type="submit" disabled={!forced.success}>
          Forçar sorteio e avançar
        </button>
      </fieldset>
    </form>
  );
}
