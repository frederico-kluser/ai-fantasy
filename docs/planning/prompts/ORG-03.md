# ORG-03 — Conferir autoridade e delegação por ato

[Etapa 11 · Simular cultura, organização e inovação](<../../../ROADMAP.md#org>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 083 de 136.
- **Pré-requisito** — [ORG-02](<ORG-02.md>) integrada e comprovada.
- **Branch** — `feat/org-03-limit-delegated-authority`.
- **Título do PR** — `feat(org): limit delegated authority`.
- **Área prevista** — `kernels/society`, `kernels/technology`, `kernels/institutions`.

## História e escopo

Quem estuda mudanças sociais precisa ver quem sabia de uma prática, quem tinha autoridade e quem pagou o custo da transformação.

- **Entrada** — Cargo, titular, jurisdição, validade, poderes e cadeia de delegação.
- **Entrega** — Autorização ou recusa por ato e histórico de contestação com fonte.
- **Referências** — [Aprendizagem](<../../engineering/village-skills.md>) · [Regressão do inventor](<../retomada-2026-12-22-inventor.patch>) · [E2](<../../../ROADMAP.md#e2>).

## Funcionamento

Dar a cargos jurisdição, período, competências e limites de delegação. Verificar a cadeia vigente no instante da ação e registrar contestação com testemunhas. Impedir ampliação implícita de competência por título ou prestígio. Resolver ciclos antes de autorizar.

## Testes obrigatórios

1. Delegar acesso a um celeiro e negar a venda do prédio pelo delegado.
2. Revogar um mandato antes do uso e preservar as decisões válidas anteriores.
3. Introduzir ciclo entre três cargos e recusar autorização.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada decisão válida remete a uma cadeia finita de poderes vigentes e limitada ao objeto da ação.
- [ ] Zero efeitos após revogação ou fora da jurisdição e contestação acessível aos participantes autorizados.
- [ ] O delegado que pode acessar o celeiro continua sem permissão de venda, inclusive em uma cadeia indireta.

## Evidência e retomada

Anexar cadeia de autorização e recusas. Em escalada indevida, localizar o primeiro elo sem competência.

**Bloqueio.** Qualquer pendência em `ORG-03` impede [ORG-04](<ORG-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
