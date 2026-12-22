# DET-06 — Resolver concorrência por bens, lugares e tempo

[Etapa 03 · Resolver o tempo e os eventos com resultado reproduzível](<../../../ROADMAP.md#det>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 022 de 136.
- **Pré-requisito** — [DET-05](<DET-05.md>) integrada e comprovada.
- **Branch** — `feat/det-06-reconcile-competing-actions`.
- **Título do PR** — `feat(det): reconcile competing actions`.
- **Área prevista** — `crates/schema`, `kernels/time`, `kernels/events`.

## História e escopo

Quem retoma a campanha precisa obter o mesmo futuro quando repete as mesmas entradas, ainda que mude a divisão em lotes.

- **Entrada** — Leitura imutável, pedidos concorrentes, recursos disputados e versões esperadas.
- **Entrega** — Reservas vencedoras e recusas vinculadas à mesma disputa, com efeitos recíprocos.
- **Referências** — [Tempo](<../../engineering/village-time.md>) · [Sorteios](<../../engineering/village-draws.md>) · [Disputas](<../../engineering/village-transactions.md>).

## Funcionamento

Gerar propostas a partir de uma leitura congelada. Agrupar conflitos por recursos compartilhados, inclusive cadeias indiretas. Resolver prioridade, desempate registrado e reserva indivisível na GPU. Aplicar todos os efeitos recíprocos de uma vencedora juntos e registrar por que as demais perderam.

## Testes obrigatórios

1. Dois compradores disputam a mesma peça e só um paga.
2. Formar cadeia A com B e B com C, mantendo A e C compatíveis quando B perde.
3. Duplicar a mesma ordem e exigir o recibo original sem novo débito.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Nenhum recurso, horário ou compromisso exclusivo tem dois vencedores incompatíveis.
- [ ] A ordem física das propostas preserva vencedores, recibos de recusa e sorteio seguinte.
- [ ] Em cada permutação, perdedores preservam os bens não comprometidos e não recebem cobranças da proposta recusada.

## Evidência e retomada

Entregar grafo de conflitos e balanços antes e depois. Se surgir efeito parcial, reabrir a fase de reserva coletiva.

**Bloqueio.** Qualquer pendência em `DET-06` impede [DET-07](<DET-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
