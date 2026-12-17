import { useEffect, useMemo, useState, type ChangeEvent, type JSX } from "react";

import type { Result } from "@ai-fantasy/engine";

import type { EngineAnswer } from "../engine/client.ts";
import type { SceneRun } from "../scene/useSceneRun.ts";
import { listCampaigns, type CampaignListing } from "../sessions/api.ts";
import { archiveTelemetry, groupTelemetry } from "./archive.ts";
import { summarize, type SceneTelemetry } from "./metrics.ts";
import { MetricsPanel } from "./MetricsPanel.tsx";
import { awaitingRubric } from "./ratings.ts";
import { SceneRatings } from "./SceneRatings.tsx";

function useCurrent({ scene, busy, sessions: { readArchive } }: SceneRun) {
  const [sample, setSample] = useState<{
    readonly scene: SceneRun["scene"];
    readonly result: Result<SceneTelemetry, string>;
  } | null>(null);
  useEffect(() => {
    if (scene === null || busy) return;
    let current = true;
    void readArchive().then((archive) => {
      if (!current) return;
      setSample({
        scene,
        result: archive.ok
          ? archiveTelemetry(archive.value.text)
          : {
              ok: false,
              error: archive.error.problems[0]?.message ?? "A fatia não está disponível.",
            },
      });
    });
    return () => {
      current = false;
    };
  }, [busy, readArchive, scene]);
  return sample?.scene === scene ? sample.result : null;
}

function useCampaigns(revision: number) {
  const [catalog, setCatalog] = useState<EngineAnswer<CampaignListing[]> | null>(null);
  useEffect(() => {
    let current = true;
    void listCampaigns().then((result) => {
      if (current) setCatalog(result);
    });
    return () => {
      current = false;
    };
  }, [revision]);
  return catalog;
}

function useGroup(campaigns: readonly CampaignListing[]) {
  const [group, setGroup] = useState<{
    readonly campaigns: readonly CampaignListing[];
    readonly result: Result<SceneTelemetry[], string>;
  } | null>(null);
  useEffect(() => {
    if (campaigns.length === 0) return;
    let current = true;
    void groupTelemetry(campaigns).then((result) => {
      if (current) setGroup({ campaigns, result });
    });
    return () => {
      current = false;
    };
  }, [campaigns]);
  return group?.campaigns === campaigns ? group.result : undefined;
}

function sourceMetrics(
  current: Result<SceneTelemetry, string> | null,
): Result<SceneTelemetry[], string> | undefined {
  if (current === null) return undefined;
  return current.ok ? { ok: true, value: [current.value] } : current;
}

function Results({
  run,
  revision,
}: {
  readonly run: SceneRun;
  readonly revision: number;
}): JSX.Element {
  const current = useCurrent(run);
  const catalog = useCampaigns(revision);
  const [selected, setSelected] = useState<readonly string[]>([]);
  const chosen = useMemo(
    () => (catalog?.ok === true ? catalog.value.filter(({ id }) => selected.includes(id)) : []),
    [catalog, selected],
  );
  const group = useGroup(chosen);
  const observations = chosen.length === 0 ? sourceMetrics(current) : group;

  return (
    <>
      <ScopeSelect
        campaigns={catalog?.ok === true ? catalog.value : []}
        selected={selected}
        onSelect={setSelected}
      />
      {catalog?.ok === false ? (
        <p role="alert">
          Erro: {catalog.error.problems[0]?.message} — Solução: reabra a avaliação.
        </p>
      ) : null}
      <Aggregate
        observations={observations}
        loading={chosen.length > 0 && group === undefined}
        showTechnical={showTelemetry(run.scene, chosen)}
      />
    </>
  );
}

function showTelemetry(scene: SceneRun["scene"], campaigns: readonly CampaignListing[]): boolean {
  if (scene === null || !awaitingRubric(scene)) return true;
  return campaigns.length > 0 && campaigns.every(({ id }) => id !== scene.location.campaign);
}

function Aggregate({
  observations,
  loading,
  showTechnical,
}: {
  readonly observations: Result<SceneTelemetry[], string> | undefined;
  readonly loading: boolean;
  readonly showTechnical: boolean;
}): JSX.Element {
  if (loading) return <p role="status">Lendo fatias gravadas…</p>;
  if (observations?.ok === false) {
    return (
      <p role="alert">Erro: {observations.error} — Solução: confira as fatias e tente novamente.</p>
    );
  }
  return (
    <MetricsPanel totals={summarize(observations?.value ?? [])} showTechnical={showTechnical} />
  );
}

interface ScopeProps {
  readonly campaigns: readonly CampaignListing[];
  readonly selected: readonly string[];
  readonly onSelect: (selection: readonly string[]) => void;
}

function ScopeSelect({ campaigns, selected, onSelect }: ScopeProps): JSX.Element | null {
  if (campaigns.length === 0) return null;
  const toggle = ({ currentTarget: { value, checked } }: ChangeEvent<HTMLInputElement>) => {
    onSelect(checked ? [...selected, value] : selected.filter((choice) => choice !== value));
  };
  const selectAll = () => {
    onSelect(campaigns.map(({ id }) => id));
  };
  const clear = () => {
    onSelect([]);
  };
  return (
    <details>
      <summary>Campanhas gravadas</summary>
      <fieldset>
        <legend>Conjunto de fatias</legend>
        <div className="scene-controls">
          <button type="button" onClick={selectAll}>
            Selecionar todas
          </button>
          <button type="button" onClick={clear} disabled={selected.length === 0}>
            Usar fatia atual
          </button>
        </div>
        {campaigns.map(({ id, title }) => (
          <label className="lock" key={id}>
            <input type="checkbox" value={id} checked={selected.includes(id)} onChange={toggle} />
            {title}
          </label>
        ))}
      </fieldset>
    </details>
  );
}

/** The evaluation screen for the current slice and sets of saved slices. */
export function EvaluationPage({ run }: { readonly run: SceneRun }): JSX.Element {
  const [revision, setRevision] = useState(0);
  const { scene } = run;
  return (
    <section aria-labelledby="evaluation-heading">
      <h2 id="evaluation-heading">Avaliação</h2>
      {scene === null ? (
        <p>
          Abra uma fatia em <a href="#/sessions">Sessões</a> para avaliar falas.
        </p>
      ) : (
        <SceneRatings
          key={`${scene.location.campaign}/${scene.location.slice}`}
          run={run}
          scene={scene}
          onSaved={() => {
            setRevision((value) => value + 1);
          }}
        />
      )}
      <Results run={run} revision={revision} />
    </section>
  );
}
