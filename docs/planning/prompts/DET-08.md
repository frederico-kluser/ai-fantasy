# DET-08 — Comparar reexecuções e localizar o primeiro desvio

[Etapa 03 · Resolver o tempo e os eventos com resultado reproduzível](<../../../ROADMAP.md#det>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 024 de 136.
- **Pré-requisito** — [DET-07](<DET-07.md>) integrada e comprovada.
- **Branch** — `test/det-08-prove-device-replay`.
- **Título do PR** — `test(det): prove device replay`.
- **Área prevista** — `crates/schema`, `kernels/time`, `kernels/events`.

## História e escopo

Quem retoma a campanha precisa obter o mesmo futuro quando repete as mesmas entradas, ainda que mude a divisão em lotes.

- **Entrada** — Receita congelada, cronologia de entradas e grade de execuções equivalentes.
- **Entrega** — Comparador por fase e registro mínimo de uma divergência reproduzível.
- **Referências** — [Tempo](<../../engineering/village-time.md>) · [Sorteios](<../../engineering/village-draws.md>) · [Disputas](<../../engineering/village-transactions.md>).

## Funcionamento

Rodar o mesmo calendário de disputas em processos limpos e com lotes de tamanhos diferentes. Capturar resumos por fase e extrair o primeiro registro divergente sem alterar o fluxo de sorteios. Conferir os resultados pequenos também contra valores escritos antes da execução.

## Testes obrigatórios

1. Cruzar três tamanhos de bloco, três cortes e duas ordens de entrada.
2. Interromper e retomar no limite de uma cobrança concorrente.
3. Alterar deliberadamente um resto na fase conhecida e localizar campo, entidade e instante.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] As 18 combinações válidas coincidem em estado, agenda, fatos e sorteios até o fim.
- [ ] A falha injetada é detectada no primeiro instante afetado e a repetição do diagnóstico não interfere no mundo.
- [ ] O diagnóstico identifica exatamente o instante e o campo adulterado, sem apontar uma fase anterior como responsável.

## Evidência e retomada

Publicar matriz de 18 resultados e menor reprodução divergente. Suspender otimizações dependentes da geometria até restaurar a igualdade.

**Bloqueio.** Qualquer pendência em `DET-08` impede [GEO-01](<GEO-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
