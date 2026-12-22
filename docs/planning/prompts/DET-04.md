# DET-04 — Ordenar propostas e reduzir sem corrida

[Etapa 03 · Resolver o tempo e os eventos com resultado reproduzível](<../../../ROADMAP.md#det>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 020 de 136.
- **Pré-requisito** — [DET-03](<DET-03.md>) integrada e comprovada.
- **Branch** — `feat/det-04-order-parallel-reductions`.
- **Título do PR** — `feat(det): order parallel reductions`.
- **Área prevista** — `crates/schema`, `kernels/time`, `kernels/events`.

## História e escopo

Quem retoma a campanha precisa obter o mesmo futuro quando repete as mesmas entradas, ainda que mude a divisão em lotes.

- **Entrada** — Propostas com prioridade, chave causal, destino e contribuição inteira.
- **Entrega** — Faixas compactadas com índices, totais de grupo e escritor identificado por resultado.
- **Referências** — [Tempo](<../../engineering/village-time.md>) · [Sorteios](<../../engineering/village-draws.md>) · [Disputas](<../../engineering/village-transactions.md>).

## Funcionamento

Implementar contagem, soma de prefixos, compactação e ordenação estável por chave total. Definir desempate de chaves iguais e dono único para escrever cada resultado. Somar em faixa que comporte todos os termos de um grupo. Separar barreiras entre blocos por despachos ordenados.

## Testes obrigatórios

1. Compactar grupos de 0, 1, 31, 32, 33 e 1.025 entradas.
2. Reordenar propostas com prioridade igual e comparar a sequência final.
3. Concentrar todas as contribuições numa mesma conta e verificar o total exato sem estouro.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada item elegível aparece uma vez e os intervalos calculados são disjuntos e completos.
- [ ] Três geometrias de lançamento válidas produzem as mesmas chaves, totais e ordem de saída.
- [ ] A contagem final dos prefixos coincide com o número de itens emitidos, inclusive no grupo vazio e no último bloco parcial.

## Evidência e retomada

Anexar offsets e reduções de um grupo adversarial. Em corrida, separar coleta, redução ordenada e escrita.

**Bloqueio.** Qualquer pendência em `DET-04` impede [DET-05](<DET-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
