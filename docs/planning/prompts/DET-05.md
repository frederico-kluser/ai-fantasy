# DET-05 — Avançar por eventos até o instante solicitado

[Etapa 03 · Resolver o tempo e os eventos com resultado reproduzível](<../../../ROADMAP.md#det>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 021 de 136.
- **Pré-requisito** — [DET-04](<DET-04.md>) integrada e comprovada.
- **Branch** — `feat/det-05-schedule-due-events`.
- **Título do PR** — `feat(det): schedule due events`.
- **Área prevista** — `crates/schema`, `kernels/time`, `kernels/events`.

## Trabalho anterior

**O que já foi feito.** O [#178](<../../evaluation/2026-12-27-legacy-comparison.md#agenda-e-contadores>) corrigiu a remarcação de eventos já atendidos e o despertar antecipado do contador cheio.

**O que falta.** Repetir na RTX os vetores de `history` e verificar o primeiro evento no limite de duas chamadas contíguas. Comparar o avanço em partes com o avanço direto. Esta ficha permanece na [fila nativa](<../../../ROADMAP.md#dag>) e exige os próprios testes e recibo.

## História e escopo

Quem retoma a campanha precisa obter o mesmo futuro quando repete as mesmas entradas, ainda que mude a divisão em lotes.

- **Entrada** — Agenda anterior, cancelamentos, substituições, fase em curso e data de parada.
- **Entrega** — Fila residual ordenada, conjunto de eventos elegíveis e próximo limite seguro de avanço.
- **Referências** — [Tempo](<../../engineering/village-time.md>) · [Sorteios](<../../engineering/village-draws.md>) · [Disputas](<../../engineering/village-transactions.md>).

## Funcionamento

Indexar prazos na GPU com chave de instante, fase, causa, entidade e revisão. Eliminar entradas superadas por cancelamento ou reagendamento. Selecionar o próximo instante devido sem percorrer segundos vazios. Eventos criados no instante atual só podem entrar em fase posterior válida.

## Testes obrigatórios

1. Avançar um mês vazio e executar apenas os cortes exigidos.
2. Reagendar uma cobrança e comprovar que a versão antiga nunca vence.
3. Criar evento no limite exato do destino e processá-lo uma única vez em duas chamadas contíguas.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] O avanço direto e o dividido têm a mesma agenda residual, próximo instante e sequência de vencimentos.
- [ ] Ciclos sem progresso e fases retroativas são recusados antes de alterar a revisão.
- [ ] O intervalo vazio não dispara uma atualização por segundo e o custo medido identifica os cortes realmente obrigatórios.

## Evidência e retomada

Guardar fila ordenada nos dois cortes e contagem de despachos. Corrigir prioridade ou calendário quando um evento desaparecer.

**Bloqueio.** Qualquer pendência em `DET-05` impede [DET-06](<DET-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
