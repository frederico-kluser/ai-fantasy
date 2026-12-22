# ORG-02 — Formar e dissolver relações domésticas

[Etapa 11 · Simular cultura, organização e inovação](<../../../ROADMAP.md#org>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 082 de 136.
- **Pré-requisito** — [ORG-01](<ORG-01.md>) integrada e comprovada.
- **Branch** — `feat/org-02-evolve-domestic-associations`.
- **Título do PR** — `feat(org): evolve domestic associations`.
- **Área prevista** — `kernels/society`, `kernels/technology`, `kernels/institutions`.

## História e escopo

Quem estuda mudanças sociais precisa ver quem sabia de uma prática, quem tinha autoridade e quem pagou o custo da transformação.

- **Entrada** — Convites, respostas, moradia disponível, responsabilidades e atos de saída.
- **Entrega** — Cronologia de formação e dissolução doméstica com efeitos materiais e afetivos separados.
- **Referências** — [Aprendizagem](<../../engineering/village-skills.md>) · [Regressão do inventor](<../retomada-2026-12-22-inventor.patch>) · [E2](<../../../ROADMAP.md#e2>).

## Funcionamento

Representar convites, consentimentos individuais, recusa, formação do lar, obrigações comuns e saída. Tratar vínculo afetivo, coabitação, sustento e propriedade separadamente. Reconciliar capacidade de moradia, cuidado e renda na data efetiva da mudança.

## Testes obrigatórios

1. Aceitar uma proposta com moradia insuficiente e adiar a mudança sem criar vaga.
2. Recusar convite e confirmar ausência de vínculo imposto.
3. Separar dois responsáveis preservando o cuidado pendente e os títulos individuais.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Toda mudança requer a manifestação aplicável e uma revisão de direitos consistente.
- [ ] Nenhuma separação apaga obrigação, criança, bem ou memória preexistente.
- [ ] Uma mudança doméstica adiada não concede acesso, presença ou consumo antecipado no novo endereço.

## Evidência e retomada

Publicar mapa temporal de convivência e obrigações. Reabrir a transação do lar se houver perda de responsabilidade.

**Bloqueio.** Qualquer pendência em `ORG-02` impede [ORG-03](<ORG-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
