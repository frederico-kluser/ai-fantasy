import { useEffect, useState, type JSX } from "react";

import { SEED_MAX } from "../engine/protocol.ts";
import { NumberField, SelectField } from "../playground/fields.tsx";
import { nameReader, type NameOf } from "../scene/transcript.ts";
import type { SceneData, SceneRun } from "../scene/useSceneRun.ts";
import { DrawControls } from "./DrawControls.tsx";
import type { InspectedCharacter, Inspection } from "./schema.ts";

function sourceOf(draw: Inspection["draws"][number]): string {
  if (draw.forced === true) {
    return "Forçado";
  }
  return draw.mode === "MOST_LIKELY" ? "Mais provável" : "Natural";
}

function DrawTable({ draws }: { readonly draws: Inspection["draws"] }): JSX.Element {
  return (
    <div className="scene-table-scroll">
      <table>
        <caption>Sorteios do passo</caption>
        <thead>
          <tr>
            <th scope="col">Seq.</th>
            <th scope="col">Finalidade</th>
            <th scope="col">Valor natural</th>
            <th scope="col">Resultado</th>
            <th scope="col">Aplicação</th>
          </tr>
        </thead>
        <tbody>
          {draws.map((draw) => (
            <tr key={draw.seq}>
              <td>{draw.seq}</td>
              <th scope="row">{draw.purpose}</th>
              <td>{draw.value}</td>
              <td>{draw.outcome}</td>
              <td>{sourceOf(draw)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function Values({
  rows,
}: {
  readonly rows: readonly { readonly label: string; readonly value: number }[];
}): JSX.Element {
  return (
    <dl className="inspector-values">
      {rows.map(({ label, value }) => (
        <div key={label}>
          <dt>{label}</dt>
          <dd>{String(value / 100).replace(".", ",")}%</dd>
        </div>
      ))}
    </dl>
  );
}

function CharacterDetails({
  who,
  nameOf,
}: {
  readonly who: InspectedCharacter;
  readonly nameOf: NameOf;
}): JSX.Element {
  return (
    <>
      <p>
        Vontade de agir {who.urge ?? "—"} · Sair {who.leave} · Ficar {who.stay}
      </p>
      {who.layers.map(({ name, values }) => (
        <details key={name}>
          <summary>{name}</summary>
          <Values rows={values} />
        </details>
      ))}
      <details>
        <summary>Laços</summary>
        {who.bonds.map(({ target, labels, values }) => (
          <section key={target}>
            <h4>{nameOf(target)}</h4>
            <p>{labels.join(", ")}</p>
            <Values rows={values} />
          </section>
        ))}
      </details>
      <details>
        <summary>Percepção do momento</summary>
        {who.perceptions.map(({ target, values }) => (
          <section key={target}>
            <h4>{nameOf(target)}</h4>
            <Values rows={values} />
          </section>
        ))}
      </details>
    </>
  );
}

function People({
  characters,
  nameOf,
}: {
  readonly characters: Inspection["characters"];
  readonly nameOf: NameOf;
}): JSX.Element | null {
  const [picked, setPicked] = useState("");
  const who = characters.find(({ id }) => String(id) === picked) ?? characters[0];
  return who === undefined ? null : (
    <>
      <SelectField
        label="Personagem no inspetor"
        value={String(who.id)}
        onChange={setPicked}
        options={characters.map(({ id }) => ({ value: String(id), label: nameOf(id) }))}
      />
      <CharacterDetails who={who} nameOf={nameOf} />
    </>
  );
}

function Calls({ calls }: { readonly calls: Inspection["calls"] }): JSX.Element {
  return (
    <>
      {calls.map(({ role, step, data }, index) => (
        <details key={index}>
          <summary>
            {role === "systemOne" ? "Leitura do SOM" : "Encenação"} · passo {step}
          </summary>
          <pre>{JSON.stringify(data, null, 2)}</pre>
        </details>
      ))}
    </>
  );
}

function Seeds({ scene, run }: { readonly scene: SceneData; readonly run: SceneRun }): JSX.Element {
  const [seeds, setSeeds] = useState(scene.setup.seeds);
  const replay = scene.lastStep !== null;
  return (
    <fieldset disabled={run.busy || replay}>
      <legend>Seeds</legend>
      {scene.continuation ? (
        <p>Seed do elenco {seeds.castSeed}</p>
      ) : (
        <NumberField
          label="Seed do elenco"
          value={seeds.castSeed}
          min={0}
          max={SEED_MAX}
          onValue={(castSeed) => {
            setSeeds((current) => ({ ...current, castSeed }));
          }}
        />
      )}
      <NumberField
        label="Seed da cena"
        value={seeds.sceneSeed}
        min={0}
        max={SEED_MAX}
        onValue={(sceneSeed) => {
          setSeeds((current) => ({ ...current, sceneSeed }));
        }}
      />
      <button type="button" onClick={() => void run.sessions.restart(seeds)}>
        Salvar e reabrir com estas seeds
      </button>
    </fieldset>
  );
}

function useInspection(inspect: SceneRun["inspect"], view: SceneData["view"]) {
  const [sample, setSample] = useState<{
    readonly view: SceneData["view"];
    readonly answer: Awaited<ReturnType<SceneRun["inspect"]>>;
  } | null>(null);
  useEffect(() => {
    let mounted = true;
    void inspect().then((answer) => {
      if (mounted) {
        setSample({ view, answer });
      }
    });
    return () => {
      mounted = false;
    };
  }, [inspect, view]);
  return { answer: sample?.answer ?? null, current: sample?.view === view };
}

/** Layered status, draws, controls and any model records of the decision point. */
export function Inspector({
  scene,
  run,
}: {
  readonly scene: SceneData;
  readonly run: SceneRun;
}): JSX.Element {
  const { answer, current } = useInspection(run.inspect, scene.view);
  const inspection = answer?.ok === true ? answer.value.inspection : null;
  const disabled = !current || run.busy || scene.lastStep !== null || scene.view.ended !== null;
  return (
    <section aria-labelledby="inspector-title" className="scene-tool">
      <h3 id="inspector-title">Inspetor</h3>
      <Seeds scene={scene} run={run} />
      {answer?.ok === false ? <p role="alert">{answer.error.problems[0]?.message}</p> : null}
      {inspection === null ? (
        <p className="hint">Consultando o estado da cena…</p>
      ) : (
        <>
          <People characters={inspection.characters} nameOf={nameReader(scene.cast)} />
          <DrawControls inspection={inspection} step={run.step} disabled={disabled} />
          <DrawTable draws={inspection.draws} />
          <Calls calls={inspection.calls} />
        </>
      )}
    </section>
  );
}
