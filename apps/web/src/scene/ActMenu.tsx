/** The typed menu used when the engine is waiting for the player's act. */
import {
  ACT_IDS,
  REQUEST_OBJECT_IDS,
  TONE_IDS,
  VOLUMES,
  canonicalize,
  cellPos,
  isPassable,
  toBp,
  type ActId,
  type ActLabel,
  type CharacterId,
  type Grid,
  type RequestObjectId,
  type ToneId,
  type Volume,
} from "@ai-fantasy/engine";
import { useState, type JSX } from "react";

import { PRESETS } from "../engine/presets.ts";
import type { PlayerMenu, SceneView } from "../engine/scene-protocol.ts";
import { optionsOf, picker, SelectField } from "../playground/fields.tsx";
import {
  takesObject,
  targetChoices,
  topicChoices,
  type TargetChoice,
  type TopicChoice,
} from "./act-options.ts";
import type { NameOf } from "./transcript.ts";

interface Draft {
  readonly act: ActId;
  readonly tone: ToneId;
  readonly target: string;
  readonly topic: string;
  readonly intensity: number;
  readonly volume: Volume;
  readonly object: RequestObjectId;
  readonly destination: string;
  readonly isFalse: boolean;
  readonly blamed?: CharacterId | undefined;
}

type Edit = (patch: Partial<Draft>) => void;

interface Props {
  readonly view: SceneView;
  readonly menu: PlayerMenu;
  readonly grid: Grid;
  readonly nameOf: NameOf;
  readonly busy: boolean;
  readonly initialAct?: ActLabel | null | undefined;
  readonly onAct: (act: ActLabel) => void;
}

const INITIAL: Draft = {
  act: "GREET",
  tone: "NEUTRAL",
  target: "GROUP",
  topic: "",
  intensity: 30,
  volume: "NORMAL",
  object: "HELP",
  destination: "",
  isFalse: false,
};
const ACT_OPTIONS = optionsOf(PRESETS.acts);
const TONE_OPTIONS = optionsOf(PRESETS.tones);
const OBJECT_OPTIONS = optionsOf(PRESETS.requestObjects);
const VOLUME_OPTIONS = [
  { value: "WHISPER", label: "Sussurro" },
  { value: "NORMAL", label: "Normal" },
  { value: "SHOUT", label: "Grito" },
];

function draftFor(act: ActLabel | null | undefined): Draft {
  if (act === null || act === undefined) {
    return INITIAL;
  }
  const target = act.targets === "GROUP" ? "GROUP" : String(act.targets[0] ?? "none");
  return {
    ...INITIAL,
    act: act.act,
    tone: act.tone,
    target,
    topic: canonicalize(act.topic),
    intensity: act.intensity / 100,
    volume: act.volume,
    isFalse: act.isFalse,
    blamed: act.blamed,
    object: act.object ?? INITIAL.object,
    destination: act.destination === undefined ? "" : String(act.destination),
  };
}

function destinationOptions(grid: Grid) {
  const cells = grid.cells.flatMap((cell, index) => {
    if (!isPassable(cell)) {
      return [];
    }
    const { x, y } = cellPos(grid, index);
    return [{ value: String(index), label: `(${String(x)}, ${String(y)})` }];
  });
  return [{ value: "", label: "Escolher célula…" }, ...cells];
}

function ExtraFields({
  draft,
  grid,
  edit,
}: {
  readonly draft: Draft;
  readonly grid: Grid;
  readonly edit: Edit;
}): JSX.Element | null {
  if (draft.act === "MOVE") {
    return (
      <SelectField
        label="Destino"
        value={draft.destination}
        options={destinationOptions(grid)}
        onChange={(destination) => {
          edit({ destination });
        }}
      />
    );
  }
  if (takesObject(draft.act)) {
    return (
      <SelectField
        label="Objeto"
        value={draft.object}
        options={OBJECT_OPTIONS}
        onChange={picker(REQUEST_OBJECT_IDS, (object) => {
          edit({ object });
        })}
      />
    );
  }
  return null;
}

function Intensity({ value, edit }: { readonly value: number; readonly edit: Edit }): JSX.Element {
  return (
    <label className="field">
      Intensidade ({value}%)
      <input
        aria-label="Intensidade"
        type="range"
        min="0"
        max="100"
        value={value}
        onChange={(event) => {
          edit({ intensity: Number(event.target.value) });
        }}
      />
    </label>
  );
}

function MannerFields({
  draft,
  edit,
}: {
  readonly draft: Draft;
  readonly edit: Edit;
}): JSX.Element {
  return (
    <>
      <SelectField
        label="Tom"
        value={draft.tone}
        options={TONE_OPTIONS}
        onChange={picker(TONE_IDS, (tone) => {
          edit({ tone });
        })}
      />
      <SelectField
        label="Volume"
        value={draft.volume}
        options={VOLUME_OPTIONS}
        onChange={picker(VOLUMES, (volume) => {
          edit({ volume });
        })}
      />
      <Intensity value={draft.intensity} edit={edit} />
      <label className="lock">
        <input
          type="checkbox"
          checked={draft.isFalse}
          onChange={(event) => {
            edit({ isFalse: event.target.checked });
          }}
        />
        Mentira
      </label>
    </>
  );
}

interface Choices {
  readonly targets: readonly TargetChoice[];
  readonly topics: readonly TopicChoice[];
  readonly target: TargetChoice | undefined;
  readonly topic: TopicChoice | undefined;
}

function menuChoices(draft: Draft, props: Props): Choices {
  const act = PRESETS.acts.find(({ id }) => id === draft.act);
  if (act === undefined) {
    throw new RangeError(`ato ausente dos presets: ${draft.act}`);
  }
  const targets = targetChoices(act, props);
  const topics = topicChoices(act, props);
  return {
    targets,
    topics,
    target: targets.find(({ value }) => value === draft.target) ?? targets[0],
    topic:
      topics.find(({ value }) => value === draft.topic) ??
      topics.find(
        ({ topic, replyTo }) =>
          canonicalize(topic) === draft.topic && String(replyTo) === draft.target,
      ) ??
      topics[0],
  };
}

function SubjectFields({
  choices,
  edit,
}: {
  readonly choices: Choices;
  readonly edit: Edit;
}): JSX.Element {
  const { target, topic, targets, topics } = choices;
  const showTarget = targets.some(({ value }) => value !== "none");
  return (
    <>
      {showTarget && topic?.replyTo === undefined ? (
        <SelectField
          label="Alvo"
          value={target?.value ?? ""}
          options={targets}
          onChange={(target) => {
            edit({ target });
          }}
        />
      ) : null}
      {topics.length > 0 ? (
        <SelectField
          label="Tópico"
          value={topic?.value ?? ""}
          options={topics}
          onChange={(topic) => {
            edit({ topic });
          }}
        />
      ) : (
        <p className="hint">Nenhum tópico disponível para este ato.</p>
      )}
    </>
  );
}

function labelOf(draft: Draft, { topic, target }: Choices): ActLabel | null {
  if (
    topic === undefined ||
    target === undefined ||
    (draft.act === "MOVE" && draft.destination === "")
  ) {
    return null;
  }
  return {
    act: draft.act,
    tone: draft.tone,
    topic: topic.topic,
    targets: topic.replyTo === undefined ? target.targets : [topic.replyTo],
    intensity: toBp(Math.round(draft.intensity * 100)),
    volume: draft.volume,
    isFalse: draft.isFalse,
    ...(draft.isFalse && draft.blamed !== undefined ? { blamed: draft.blamed } : {}),
    ...(takesObject(draft.act) ? { object: draft.object } : {}),
    ...(draft.act === "MOVE" ? { destination: Number(draft.destination) } : {}),
  };
}

/** Turns the player's menu choices into an act for the engine to validate. */
export function ActMenu(props: Props): JSX.Element {
  const [draft, setDraft] = useState(() => draftFor(props.initialAct));
  const edit: Edit = (patch) => {
    setDraft((current) => ({ ...current, ...patch }));
  };
  const choices = menuChoices(draft, props);
  const label = labelOf(draft, choices);
  const submit = (event: React.SubmitEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (label !== null && !props.busy) {
      props.onAct(label);
    }
  };
  return (
    <form onSubmit={submit}>
      <fieldset disabled={props.busy}>
        <legend>Seu ato</legend>
        <SelectField
          label="Ato"
          value={draft.act}
          options={ACT_OPTIONS}
          onChange={picker(ACT_IDS, (act) => {
            edit({ act, topic: "" });
          })}
        />
        <SubjectFields choices={choices} edit={edit} />
        <ExtraFields draft={draft} grid={props.grid} edit={edit} />
        <MannerFields draft={draft} edit={edit} />
        <button type="submit" disabled={label === null}>
          Enviar ato
        </button>
      </fieldset>
    </form>
  );
}
