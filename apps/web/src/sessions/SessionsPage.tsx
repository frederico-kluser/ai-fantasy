import { useEffect, useState, type JSX } from "react";

import type { EngineAnswer } from "../engine/client.ts";
import { InputField } from "../playground/fields.tsx";
import type { SceneData, SceneRun } from "../scene/useSceneRun.ts";
import { listCampaigns, type CampaignListing, type SceneLocation } from "./api.ts";
import { TranscriptDownload } from "./TranscriptDownload.tsx";

type LoadMode = "RESUME" | "REPLAY";
type Open = (location: SceneLocation, mode: LoadMode) => void;

function useCampaigns(revision: number): EngineAnswer<CampaignListing[]> | null {
  const [catalog, setCatalog] = useState<EngineAnswer<CampaignListing[]> | null>(null);
  useEffect(() => {
    let active = true;
    void listCampaigns().then((listed) => {
      if (active) {
        setCatalog(listed);
      }
    });
    return () => {
      active = false;
    };
  }, [revision]);
  return catalog;
}

interface SaveProps {
  readonly scene: SceneData;
  readonly run: SceneRun;
  readonly onSaved: () => void;
}

function SaveCurrent({ scene, run, onSaved }: SaveProps): JSX.Element {
  const [title, setTitle] = useState(scene.location.title);
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        void run.sessions.save(title.trim()).then((saved) => {
          if (saved !== null) {
            onSaved();
          }
        });
      }}
    >
      <fieldset disabled={run.busy}>
        <legend>Fatia atual</legend>
        {scene.location.saved ? (
          <p>
            {scene.location.title} · fatia {scene.location.slice}
          </p>
        ) : (
          <InputField label="Nome da campanha" value={title} onChange={setTitle} />
        )}
        <button type="submit" disabled={title.trim() === ""}>
          Salvar fatia atual
        </button>
        <TranscriptDownload lines={scene.transcript} />
      </fieldset>
    </form>
  );
}

function SavedSlice({
  location,
  open,
  busy,
}: {
  readonly location: SceneLocation;
  readonly open: Open;
  readonly busy: boolean;
}): JSX.Element {
  return (
    <li>
      <button
        type="button"
        disabled={busy}
        onClick={() => {
          open(location, "RESUME");
        }}
      >
        Carregar fatia {location.slice}
      </button>
      <button
        type="button"
        disabled={busy}
        onClick={() => {
          open(location, "REPLAY");
        }}
      >
        Reproduzir fatia {location.slice}
      </button>
    </li>
  );
}

function SavedCampaign({
  campaign,
  open,
  busy,
}: {
  readonly campaign: CampaignListing;
  readonly open: Open;
  readonly busy: boolean;
}): JSX.Element {
  return (
    <section aria-label={campaign.title} className="scene-tool">
      <h3>{campaign.title}</h3>
      <ul aria-label="Fatias gravadas">
        {campaign.sliceIds.map((slice) => {
          const location = { campaign: campaign.id, title: campaign.title, slice, saved: true };
          return <SavedSlice key={slice} location={location} busy={busy} open={open} />;
        })}
      </ul>
    </section>
  );
}

function CampaignList({
  catalog,
  open,
  busy,
}: {
  readonly catalog: EngineAnswer<CampaignListing[]> | null;
  readonly open: Open;
  readonly busy: boolean;
}): JSX.Element {
  if (catalog === null) {
    return <p role="status">Carregando campanhas…</p>;
  }
  if (!catalog.ok) {
    return (
      <p className="problems" role="alert">
        Erro: {catalog.error.problems[0]?.message} — Solução: reabra a tela de sessões.
      </p>
    );
  }
  const saved = catalog.value.filter(({ sliceIds }) => sliceIds.length > 0);
  if (saved.length === 0) {
    return <p>Nenhuma fatia gravada.</p>;
  }
  return (
    <>
      {saved.map((campaign) => (
        <SavedCampaign key={campaign.id} campaign={campaign} open={open} busy={busy} />
      ))}
    </>
  );
}

/** The library of the local server, through the same scene controller used during play. */
export function SessionsPage({ run }: { readonly run: SceneRun }): JSX.Element {
  const [revision, setRevision] = useState(0);
  const catalog = useCampaigns(revision);
  const open: Open = (location, mode) => {
    const route = window.location.hash;
    void run.sessions.load(location, mode).then((scene) => {
      if (scene !== null && window.location.hash === route) {
        window.location.hash = "/scene";
      }
    });
  };
  const { scene } = run;
  return (
    <section aria-labelledby="sessions-title">
      <h2 id="sessions-title">Sessões</h2>
      {scene !== null && scene.lastStep === null ? (
        <SaveCurrent
          key={scene.location.campaign}
          scene={scene}
          run={run}
          onSaved={() => {
            setRevision((previous) => previous + 1);
          }}
        />
      ) : null}
      {run.failure?.kind === "session" ? (
        <p className="problems" role="alert">
          Erro: {run.failure.problems.map(({ message }) => message).join(" ")} — Solução: confira a
          sessão e tente novamente.
        </p>
      ) : null}
      <CampaignList catalog={catalog} open={open} busy={run.busy} />
    </section>
  );
}
