import { PLACE_IDS, WEATHER_IDS } from "@ai-fantasy/engine";
import { useState, type JSX } from "react";

import { PRESETS } from "../engine/presets.ts";
import { SEED_MAX } from "../engine/protocol.ts";
import type { SceneSetting } from "../engine/session-protocol.ts";
import {
  InputField,
  NumberField,
  integerIn,
  optionsOf,
  picker,
  SelectField,
} from "../playground/fields.tsx";
import { minuteOf, randomSeed, timeOf } from "../playground/values.ts";
import { nameReader } from "../scene/transcript.ts";
import type { SceneData, SceneRun } from "../scene/useSceneRun.ts";
import type { NextSlice } from "./control.ts";

type Settings = NextSlice["settings"];
type Groups = Readonly<Record<number, number>>;
type SceneFields = Pick<SceneSetting, "place" | "grid" | "weather" | "startMinute">;

function firstSettings({
  place,
  grid,
  weather,
  startMinute,
  naturalTag,
  player,
}: SceneSetting): Settings {
  return { place, grid, weather, startMinute, naturalTag, player };
}

function togetherOf(groups: Groups, cast: SceneData["cast"]): number[][] {
  const gathered = new Map<number, number[]>();
  for (const { id } of cast) {
    const group = groups[id] ?? 0;
    if (group > 0) {
      gathered.set(group, [...(gathered.get(group) ?? []), id]);
    }
  }
  return [...gathered.entries()].sort(([a], [b]) => a - b).map(([, ids]) => ids);
}

interface GroupProps {
  readonly cast: SceneData["cast"];
  readonly groups: Groups;
  readonly onGroup: (id: number, group: number) => void;
}

function TogetherFields({ cast, groups, onGroup }: GroupProps): JSX.Element {
  const nameOf = nameReader(cast);
  const options = [
    { value: "0", label: "Sozinho(a)" },
    ...cast.map((_, index) => ({
      value: String(index + 1),
      label: `Grupo ${String(index + 1)}`,
    })),
  ];
  return (
    <fieldset>
      <legend>Quem passou o intervalo junto</legend>
      {cast.map(({ id }) => (
        <SelectField
          key={id}
          label={nameOf(id)}
          value={String(groups[id] ?? 0)}
          options={options}
          onChange={(value) => {
            onGroup(id, Number(value));
          }}
        />
      ))}
    </fieldset>
  );
}

interface SettingProps {
  readonly settings: Settings;
  readonly edit: (changes: Partial<SceneFields>) => void;
}

function TimeField({ settings, edit }: SettingProps): JSX.Element {
  return (
    <InputField
      label="Horário da próxima fatia"
      type="time"
      value={timeOf(settings.startMinute)}
      onChange={(value) => {
        const startMinute = minuteOf(value);
        if (startMinute !== null) {
          edit({ startMinute });
        }
      }}
    />
  );
}

function SettingFields({ settings, edit }: SettingProps): JSX.Element {
  const places = optionsOf(PRESETS.places);
  return (
    <>
      <SelectField
        label="Lugar da próxima fatia"
        value={settings.place}
        options={places}
        onChange={picker(PLACE_IDS, (place) => {
          edit({ place, grid: place });
        })}
      />
      <SelectField
        label="Gabarito da próxima grade"
        value={settings.grid ?? settings.place}
        options={places}
        onChange={picker(PLACE_IDS, (grid) => {
          edit({ grid });
        })}
      />
      <SelectField
        label="Clima da próxima fatia"
        value={settings.weather}
        options={optionsOf(PRESETS.weathers)}
        onChange={picker(WEATHER_IDS, (weather) => {
          edit({ weather });
        })}
      />
      <TimeField settings={settings} edit={edit} />
    </>
  );
}

interface Props {
  readonly scene: SceneData;
  readonly run: SceneRun;
  readonly onOpened: () => void;
}

function useContinuation({ scene, run, onOpened }: Props) {
  const [text, setText] = useState("24");
  const [groups, setGroups] = useState<Groups>({});
  const [settings, setSettings] = useState(() => firstSettings(scene.setup));
  const [seed, setSeed] = useState(randomSeed);
  const hours = integerIn(text, 0, Number.MAX_SAFE_INTEGER);
  const edit = (changes: Partial<SceneFields>) => {
    setSettings((current) => ({ ...current, ...changes }));
  };
  const submit = (event: React.SubmitEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (hours !== null && !run.busy) {
      const gap = { hours, together: togetherOf(groups, scene.cast) };
      void run.sessions.continue({ gap, settings, seed }).then((opened) => {
        if (opened !== null) {
          onOpened();
        }
      });
    }
  };
  return { text, setText, groups, setGroups, settings, seed, setSeed, hours, edit, submit };
}

/** Chooses the gap and the next setting before applying continuity in the worker. */
export function ContinuationForm(props: Props): JSX.Element {
  const { scene, run } = props;
  const { text, setText, groups, setGroups, settings, seed, setSeed, hours, edit, submit } =
    useContinuation(props);
  return (
    <form onSubmit={submit} className="scene-tool">
      <fieldset disabled={run.busy}>
        <legend>Próxima fatia</legend>
        <InputField
          label="Horas de intervalo"
          type="number"
          min={0}
          value={text}
          onChange={setText}
        />
        <TogetherFields
          cast={scene.cast}
          groups={groups}
          onGroup={(id, group) => {
            setGroups((current) => ({ ...current, [id]: group }));
          }}
        />
        <SettingFields settings={settings} edit={edit} />
        <NumberField
          label="Seed da próxima fatia"
          min={0}
          max={SEED_MAX}
          onValue={setSeed}
          value={seed}
        />
        <button type="submit" disabled={hours === null}>
          Começar próxima fatia
        </button>
      </fieldset>
    </form>
  );
}
