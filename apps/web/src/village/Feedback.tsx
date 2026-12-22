import type { JSX } from "react";
import type { VillagePhase } from "./client.ts";
import type { VillageIssue } from "./protocol.ts";
import type { VillageControls } from "./useVillage.ts";

const errors: Record<VillageIssue, string> = {
  DATE: "Erro: data inválida — Solução: escolha uma data posterior à confirmada, até 01/01/0051. Fevereiro tem 28 dias.",
  CAPACITY: "Erro: faltam vagas nas casas — Solução: aumente a capacidade em moradias e famílias.",
  CONFIG: "Erro: composição incompatível — Solução: reveja a população e os vínculos familiares.",
  OFFLINE:
    "Erro: sem resposta do servidor local — Solução: verifique o arquivo antes de continuar.",
  CONFLICT: "Erro: a campanha mudou em outra operação — Solução: reabra a revisão salva.",
  NOT_FOUND: "Erro: campanha não encontrada — Solução: confira o código e o servidor local.",
  DAMAGED:
    "Erro: a revisão falhou na verificação — Solução: confira o arquivo e a versão desta campanha.",
  WORKER: "Erro: o executor parou — Solução: recarregue a página e reabra a campanha.",
  PROTOCOL: "Erro: resposta incompatível — Solução: recarregue a página e verifique a campanha.",
};

const phrases: Record<VillagePhase, string> = {
  IDLE: "",
  FAILED: "",
  CREATING: "Criando e gravando a fundação…",
  OPENING: "Conferindo a última revisão…",
  RUNNING: "Avanço em curso.",
  PAUSING: "Pausa solicitada. Concluindo a gravação em curso…",
  CANCELLING: "Cancelamento solicitado. Concluindo a gravação em curso…",
  PAUSED: "Avanço pausado.",
  CANCELLED: "Avanço cancelado.",
  READY: "Revisão confirmada.",
};

/** A single live message changes on phase transitions, not on every calendar cut. */
export function Feedback({
  controls,
  problem,
}: {
  readonly controls: VillageControls;
  readonly problem?: string;
}): JSX.Element {
  const { phase, error } = controls.status;
  const message = problem || (error === null ? "" : errors[error]);
  return (
    <>
      <p className="village-status" role="status">
        {phrases[phase]}
      </p>
      {message ? (
        <p className="village-alert" role="alert">
          {message}
        </p>
      ) : null}
    </>
  );
}
