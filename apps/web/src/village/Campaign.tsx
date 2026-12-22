import { HORIZON_SECONDS } from "@ai-fantasy/engine";
import { useEffect, useRef, useState, type SubmitEvent, type JSX } from "react";

import { Feedback } from "./Feedback.tsx";
import type { VillageView } from "./protocol.ts";
import type { VillageControls } from "./useVillage.ts";

interface Props {
  readonly view: VillageView;
  readonly controls: VillageControls;
}

function Progress({ view }: { readonly view: VillageView }) {
  const elapsed = (view.at - view.from) / 86400;
  const planned = (view.target - view.from) / 86400;
  return (
    <div className="village-progress">
      <div>
        <span>Última data confirmada</span>
        <strong aria-label="Última data confirmada">{view.date}</strong>
      </div>
      <div>
        <span>Revisão</span>
        <strong aria-label="Revisão confirmada">{view.revision}</strong>
      </div>
      {planned > 0 ? (
        <div className="village-track">
          <progress aria-label="Progresso confirmado" value={elapsed} max={planned} />
          <small>
            {elapsed} de {planned} dias · Destino {view.targetDate}
          </small>
        </div>
      ) : null}
    </div>
  );
}

function nextDate(view: VillageView) {
  if (view.at < view.target) return view.targetDate;
  const year = Number(view.date.slice(-4));
  return `01/01/${String(Math.min(51, year + 1)).padStart(4, "0")}`;
}

function BatchButtons({ controls, view }: Props) {
  const { phase } = controls.status;
  const runs = phase === "RUNNING";
  const wait = phase === "PAUSING" || phase === "CANCELLING";
  const active = runs || wait;
  const resume = () => {
    controls.send({ kind: "RESUME", campaign: view.campaign, revision: view.revision });
  };
  return (
    <div className="village-buttons">
      <button
        type={active ? "button" : "submit"}
        disabled={controls.busy && !active}
        aria-disabled={wait}
        onClick={() => {
          if (runs) controls.stop("PAUSE");
        }}
      >
        {active ? "Pausar avanço" : "Avançar"}
      </button>
      {active ? (
        <button type="button" disabled={wait} onClick={() => controls.stop("CANCEL")}>
          Cancelar avanço
        </button>
      ) : null}
      {!controls.busy && view.at < view.target ? (
        <button type="button" onClick={resume}>
          Retomar avanço
        </button>
      ) : null}
    </div>
  );
}

function TargetDate({ controls, view }: Props) {
  const [draft, setDraft] = useState({ at: view.at, text: nextDate(view) });
  const destination = draft.at === view.at ? draft.text : nextDate(view);
  function advance(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    controls.send({
      kind: "ADVANCE",
      campaign: view.campaign,
      revision: view.revision,
      date: destination.trim(),
    });
  }
  return (
    <form onSubmit={advance}>
      <label>
        Data de destino
        <input
          value={destination}
          maxLength={10}
          onChange={(event) => {
            setDraft({ at: view.at, text: event.target.value });
          }}
          aria-describedby="date-help"
          readOnly={controls.busy}
        />
      </label>
      <BatchButtons controls={controls} view={view} />
    </form>
  );
}

function Calendar({ controls, view }: Props) {
  const calendar = useRef<HTMLElement>(null);
  useEffect(() => {
    calendar.current?.focus();
  }, []);
  const { phase, error } = controls.status;
  const canCheck = phase === "FAILED" && error !== "DATE" && error !== "WORKER";
  return (
    <section
      className="village-sheet village-calendar"
      aria-label="Calendário da vila"
      ref={calendar}
      tabIndex={-1}
    >
      <Progress view={view} />
      {view.at === HORIZON_SECONDS ? (
        <p>Fim dos 50 anos do calendário.</p>
      ) : (
        <>
          <TargetDate controls={controls} view={view} />
          <small id="date-help">
            Informe uma data posterior em dia/mês/ano, até 01/01/0051. Pausar ou cancelar conclui
            apenas o lote atual, de até 90 dias.
          </small>
        </>
      )}
      <Feedback controls={controls} />
      {canCheck ? (
        <button
          type="button"
          onClick={() => {
            controls.send({ kind: "OPEN", campaign: view.campaign });
          }}
        >
          Verificar arquivo
        </button>
      ) : null}
    </section>
  );
}

const groups = [
  { name: "Crianças", range: "0 a 12 anos", stages: ["INFANT", "CHILD"] },
  { name: "Adolescentes", range: "13 a 17 anos", stages: ["ADOLESCENT"] },
  { name: "Adultos", range: "18 a 64 anos", stages: ["ADULT"] },
  { name: "Idosos", range: "65 anos ou mais", stages: ["ELDER"] },
];

function Ages({ view }: { readonly view: VillageView }) {
  return (
    <section className="village-sheet village-ages" aria-labelledby="age-title">
      <h3 id="age-title">Idades dos moradores</h3>
      <p>População fixa de {view.people.length} pessoas.</p>
      <table aria-label="Moradores por idade">
        <thead>
          <tr>
            <th scope="col">Grupo</th>
            <th scope="col">Pessoas</th>
          </tr>
        </thead>
        <tbody>
          {groups.map((group) => {
            const count = view.people.filter((person) =>
              group.stages.includes(person.stage),
            ).length;
            return (
              <tr key={group.name}>
                <th scope="row">
                  {group.name}
                  <small>{group.range}</small>
                </th>
                <td>
                  <meter min={0} max={view.people.length} value={count} aria-hidden="true" />
                  {count}
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </section>
  );
}

function Details({ view }: { readonly view: VillageView }) {
  return (
    <section className="village-sheet village-details" aria-labelledby="facts-title">
      <h3 id="facts-title">Fundação</h3>
      <dl>
        <div>
          <dt>Lares</dt>
          <dd>{view.homes}</dd>
        </div>
        <div>
          <dt>Vagas por casa</dt>
          <dd>{view.config.capacity}</dd>
        </div>
        <div>
          <dt>Oficinas</dt>
          <dd>{view.workshops}</dd>
        </div>
        <div>
          <dt>Trabalhadores</dt>
          <dd>{view.workers}</dd>
        </div>
      </dl>
      <details>
        <summary>Conferir revisão do painel</summary>
        <p>
          Revisão {view.revision} · {view.personDays} pessoa-dias desde a fundação.
        </p>
        <p>
          Bloco de origem <code>{view.block}</code>
        </p>
        <p>
          Hash do estado <code>{view.hash}</code>
        </p>
      </details>
    </section>
  );
}

/** A frozen panel retains its own date while the confirmed cursor continues to update. */
export function Campaign({ view, controls }: Props): JSX.Element {
  const [frozen, setFrozen] = useState<VillageView | null>(null);
  const panel = frozen ?? view;
  return (
    <>
      <Calendar controls={controls} view={view} />
      <div className="village-panel">
        <p>
          {frozen ? "Painel pausado em" : "Painel de"}{" "}
          <strong aria-label="Data do painel">{panel.date}</strong>
        </p>
        <button
          type="button"
          onClick={() => {
            setFrozen(frozen ? null : view);
          }}
        >
          {frozen ? "Atualizar painel" : "Pausar painel"}
        </button>
      </div>
      <div className="village-columns">
        <Ages view={panel} />
        <Details view={panel} />
      </div>
      <p className="village-note">
        O calendário acompanha o envelhecimento do grupo inicial. Nascimentos, mortes e mudanças de
        trabalho ficam fora deste acompanhamento.
      </p>
    </>
  );
}
