# COG-08 — Provar consequências da história de vida

[Etapa 09 · Dar escolhas e perspectivas próprias aos moradores](<../../../ROADMAP.md#cog>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 072 de 136.
- **Pré-requisito** — [COG-07](<COG-07.md>) integrada e comprovada.
- **Branch** — `test/cog-08-compare-matched-life-histories`.
- **Título do PR** — `test(cog): compare matched life histories`.
- **Área prevista** — `kernels/mind`, `kernels/encounters`, `kernels/relationships`.

## Trabalho anterior

**O que já foi feito.** O [registro de DIL-03](<DIL-03.md#retomada-do-protótipo-arquivado>) preserva a referência do protótipo. A experiência de 48 trajetórias e 72 pares registrou a primeira escolha diferente em 12 pares e preservou os 12 controles cegos.

**O que falta.** Reproduzir os pares no motor nativo, localizar o primeiro fato que muda a decisão e conferir os efeitos públicos e privados sem revelar o antecedente oculto. Esta ficha permanece na [fila nativa](<../../../ROADMAP.md#dag>) e exige os próprios testes e recibo.

## História e escopo

Quem investiga uma ação precisa separar o fato ocorrido, a lembrança de quem agiu e o que outra pessoa podia inferir naquele momento.

- **Entrada** — Família de controle com diferenças conhecidas e pares de observadores cegos.
- **Entrega** — Relatório por par sobre intenção, ato confirmado, percepção e persistência do efeito.
- **Referências** — [Crenças](<../../engineering/village-claims.md>) · [Planos](<../../engineering/village-plans.md>) · [Encontros](<../../engineering/village-encounters.md>).

## Funcionamento

Traduzir os casos sintéticos de DIL-03 em entradas nativas. Manter situação pública e recursos comuns, mudar uma experiência anterior, acompanhar lembrança, intenção, ato e testemunha. Congelar antecipadamente pares que devem divergir, permanecer iguais ou admitir inação.

## Testes obrigatórios

1. Reproduzir as 48 trajetórias e as 72 comparações do cenário herdado.
2. Manter iguais os 12 pares cegos sem acesso à diferença relevante.
3. Reverter a ordem dos casos e abrir um checkpoint anterior à correção da notícia.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Os pares cegos permanecem equivalentes nas saídas autorizadas e cada diferença prevista possui caminho causal completo.
- [ ] Nenhum fato privado vaza para o controle e nenhuma reabertura altera a decisão já confirmada.
- [ ] Os 12 pares cegos conservam igualdade após inverter a ordem de avaliação e restaurar o histórico anterior à notícia.

## Evidência e retomada

Publicar tabela por par, hipótese e primeira divergência. Se uma regra tiver mudado, documentar a diferença e aprovar um novo vetor antes de medir novamente.

**Bloqueio.** Qualquer pendência em `COG-08` impede [TRC-01](<TRC-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
