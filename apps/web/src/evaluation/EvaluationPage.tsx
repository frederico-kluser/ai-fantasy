import { useEffect, useState, type JSX } from "react";

import type { Result } from "@ai-fantasy/engine";

import type { EngineAnswer } from "../engine/client.ts";
import type { SceneRun } from "../scene/useSceneRun.ts";
import { listCampaigns, type CampaignListing } from "../sessions/api.ts";
import { archiveTelemetry, campaignTelemetry } from "./archive.ts";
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

function useGroup(campaign: CampaignListing | undefined) {
  const [group, setGroup] = useState<{
    readonly campaign: CampaignListing;
    readonly result: Result<SceneTelemetry[], string>;
  } | null>(null);
  useEffect(() => {
    if (campaign === undefined) return;
    let current = true;
    void campaignTelemetry(campaign).then((result) => {
      if (current) setGroup({ campaign, result });
    });
    return () => {
      current = false;
    };
  }, [campaign]);
  return group?.campaign === campaign ? group?.result : undefined;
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
  const [selected, setSelected] = useState("");
  const campaigns = catalog?.ok === true ? catalog.value : [];
  const campaign = campaigns.find(({ id }) => id === selected);
  const group = useGroup(campaign);
  const observations = campaign === undefined ? sourceMetrics(current) : group;
  const visible = showTelemetry(run.scene, campaign);

  return (
    <>
      <ScopeSelect campaigns={campaigns} selected={selected} onSelect={setSelected} />
      {catalog?.ok === false ? (
        <p role="alert">
          Erro: {catalog.error.problems[0]?.message} — Solução: reabra a avaliação.
        </p>
      ) : null}
      <Aggregate
        observations={observations}
        loading={campaign !== undefined && group === undefined}
        showTechnical={visible}
      />
    </>
  );
}

function showTelemetry(scene: SceneRun["scene"], campaign: CampaignListing | undefined): boolean {
  if (scene === null || !awaitingRubric(scene)) return true;
  return campaign !== undefined && campaign.id !== scene.location.campaign;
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

function ScopeSelect({
  campaigns,
  selected,
  onSelect,
}: {
  readonly campaigns: readonly CampaignListing[];
  readonly selected: string;
  readonly onSelect: (selection: string) => void;
}): JSX.Element {
  return (
    <label className="field">
      Conjunto de fatias
      <select
        value={selected}
        onChange={(event) => {
          onSelect(event.currentTarget.value);
        }}
      >
        <option value="">Fatia atual</option>
        {campaigns.map(({ id, title }) => (
          <option key={id} value={id}>
            {title}
          </option>
        ))}
      </select>
    </label>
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
