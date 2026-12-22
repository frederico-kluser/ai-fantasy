/** Manual campaign creation and recovery by stable numeric reference. */
import { useState, type SubmitEvent, type JSX } from "react";
import { Feedback } from "./Feedback.tsx";
import { campaignId, setupSchema } from "./protocol.ts";
import type { VillageControls } from "./useVillage.ts";

interface SetupProps {
  readonly controls: VillageControls;
  readonly problem: (text: string) => void;
  readonly message?: string;
}

function numeric(value: FormDataEntryValue | null) {
  return typeof value === "string" && /^\d+$/.test(value) ? Number(value) : Number.NaN;
}

function setupIssue(field: PropertyKey | undefined) {
  if (field === "seed")
    return "Erro: semente inválida — Solução: use um inteiro de 0 a 4294967295.";
  if (field === "capacity")
    return "Erro: número de vagas inválido — Solução: escolha de 1 a 300 vagas por casa.";
  return "Erro: população inválida — Solução: escolha de 100 a 300 moradores inteiros.";
}

function submitSetup(event: SubmitEvent<HTMLFormElement>, { controls, problem }: SetupProps) {
  event.preventDefault();
  const data = new FormData(event.currentTarget);
  const parsed = setupSchema.safeParse({
    population: numeric(data.get("population")),
    seed: numeric(data.get("seed")),
    capacity: numeric(data.get("capacity")),
    parents: numeric(data.get("parents")),
  });
  if (!parsed.success) {
    problem(setupIssue(parsed.error.issues[0]?.path[0]));
    return;
  }
  problem("");
  // The local archive address is independent of all simulation choices.
  const campaign = crypto.getRandomValues(new Uint32Array(1))[0] || 1;
  controls.send({ kind: "CREATE", campaign, config: parsed.data });
}

function AdvancedSettings() {
  return (
    <details>
      <summary>Configurar moradias e famílias</summary>
      <div className="village-fields">
        <label>
          Vagas por casa
          <input name="capacity" inputMode="numeric" defaultValue="6" />
        </label>
        <label>
          Pais por menor
          <select name="parents" defaultValue="2">
            <option value="1">1</option>
            <option value="2">2</option>
          </select>
        </label>
      </div>
    </details>
  );
}

function Preview({ size }: { readonly size: string }) {
  const count = numeric(size);
  if (count < 100 || count > 300 || !Number.isInteger(count))
    return <p>Escolha de 100 a 300 moradores.</p>;
  const homes = Math.ceil(count / 4);
  const children = Math.floor(count / 4);
  const workshops = Math.ceil(Math.floor(count / 2) / 25);
  return (
    <dl className="village-preview" aria-label="Composição prevista">
      <div>
        <dt>Lares</dt>
        <dd>{homes}</dd>
      </div>
      <div>
        <dt>Menores</dt>
        <dd>{children}</dd>
      </div>
      <div>
        <dt>Oficinas</dt>
        <dd>{workshops}</dd>
      </div>
    </dl>
  );
}

function NewVillage(props: SetupProps) {
  const [size, setSize] = useState("100");
  return (
    <form
      className="village-sheet"
      aria-labelledby="new-village"
      noValidate
      onSubmit={(event) => {
        submitSetup(event, props);
      }}
    >
      <h3 id="new-village">Nova vila</h3>
      <p>A mesma semente e as mesmas escolhas recriam a população inicial.</p>
      <div className="village-fields">
        <label htmlFor="founders">Moradores</label>
        <label htmlFor="village-seed">Semente</label>
        <input
          id="founders"
          name="population"
          inputMode="numeric"
          value={size}
          aria-describedby="founders-range"
          onChange={(event) => {
            setSize(event.target.value);
          }}
        />
        <input id="village-seed" name="seed" inputMode="numeric" defaultValue="711" />
        <small id="founders-range">De 100 a 300</small>
      </div>
      <Preview size={size} />
      <AdvancedSettings />
      {props.message !== undefined ? (
        <Feedback problem={props.message} controls={props.controls} />
      ) : null}
      <button className="village-primary" type="submit" disabled={props.controls.busy}>
        Criar vila
      </button>
    </form>
  );
}

function OpenByCode({
  controls,
  problem,
  open,
}: SetupProps & { readonly open: (id: number) => void }) {
  function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    const input = campaignId.safeParse(numeric(new FormData(event.currentTarget).get("code")));
    if (!input.success) {
      problem("Erro: código inválido — Solução: digite o número da campanha salva.");
      return;
    }
    open(input.data);
  }
  return (
    <form onSubmit={submit}>
      <label>
        Código da campanha
        <input name="code" inputMode="numeric" autoComplete="off" />
      </label>
      <button type="submit" disabled={controls.busy}>
        Abrir por código
      </button>
    </form>
  );
}

function Reopen({ controls, problem, message }: SetupProps) {
  const last = controls.last;
  function open(campaign: number) {
    problem("");
    controls.send({ kind: "OPEN", campaign });
  }
  return (
    <section className="village-sheet village-reopen" aria-labelledby="open-village">
      <h3 id="open-village">Retomar campanha</h3>
      {last ? (
        <div className="village-last">
          <p>Última confirmação neste navegador</p>
          <strong>{last.date}</strong>
          <small>
            Campanha {last.campaign} · revisão {last.revision}
          </small>
          <button
            type="button"
            disabled={controls.busy}
            onClick={() => {
              open(last.campaign);
            }}
          >
            Reabrir última vila
          </button>
        </div>
      ) : (
        <p>As campanhas ficam no servidor local. Use o código que aparece na vila.</p>
      )}
      <OpenByCode controls={controls} problem={problem} open={open} />
      {message !== undefined ? <Feedback problem={message} controls={controls} /> : null}
    </section>
  );
}

/** Native labelled form controls keep manual entry and recovery independent. */
export function Settings({ controls }: { readonly controls: VillageControls }): JSX.Element {
  const [notice, setNotice] = useState({ creating: true, text: "" });
  const creating = notice.creating ? { message: notice.text } : {};
  const opening = notice.creating ? {} : { message: notice.text };
  const { campaign } = controls.status;
  return (
    <>
      <div className="village-columns">
        <NewVillage
          controls={controls}
          problem={(text) => {
            setNotice({ creating: true, text });
          }}
          {...creating}
        />
        <Reopen
          controls={controls}
          problem={(text) => {
            setNotice({ creating: false, text });
          }}
          {...opening}
        />
      </div>
      {campaign !== null ? (
        <p className="village-reference">
          Código solicitado <strong>{campaign}</strong>
        </p>
      ) : null}
    </>
  );
}
