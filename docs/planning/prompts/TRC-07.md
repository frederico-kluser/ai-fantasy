# TRC-07 — Liquidar espólios entre gerações

[Etapa 10 · Fechar a economia e a transmissão de patrimônio](<../../../ROADMAP.md#trc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 079 de 136.
- **Pré-requisito** — [TRC-06](<TRC-06.md>) integrada e comprovada.
- **Branch** — `feat/trc-07-settle-estates-and-debts`.
- **Título do PR** — `feat(trc): settle estates and debts`.
- **Área prevista** — `kernels/ledger`, `kernels/market`, `kernels/rights`.

## História e escopo

Quem acompanha uma família precisa conferir de onde veio cada bem, quem tinha direito de usá-lo e por que o saldo mudou.

- **Entrada** — Ativos e dívidas na abertura do espólio, direitos de terceiros e sucessores elegíveis.
- **Entrega** — Mapa de liquidação, partilha, retenção e insolvência com origem e destino.
- **Referências** — [Lançamentos](<../../engineering/village-ledgers.md>) · [Direitos](<../../engineering/village-rights.md>) · [Crédito](<../../engineering/village-credit.md>).

## Funcionamento

Congelar inventário da data de falecimento, preservar direitos de terceiros e ordenar dívidas pelo regime vigente. Distribuir bens divisíveis por regra de restos e objetos únicos por atribuição exclusiva. Manter casos contestados em conta pendente e registrar insolvência.

## Testes obrigatórios

1. Dividir 11 unidades entre três herdeiros e justificar os restos.
2. Liquidar um espólio de 8 com dívida de 12 e registrar o destino dos 4 restantes.
3. Herdar imóvel alugado e manter a vigência do contrato de uso.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada ativo aparece uma vez entre distribuição, pagamento, retenção ou perda justificada.
- [ ] Nenhuma obrigação desaparece na sucessão e todo direito anterior continua consultável na data correta.
- [ ] No caso insolvente, o destino dos quatro restantes aparece no histórico sem criação de moeda.

## Evidência e retomada

Entregar razão do espólio e conferência por herdeiro. Voltar ao inventário congelado se a partilha alterar o passado.

**Bloqueio.** Qualquer pendência em `TRC-07` impede [TRC-08](<TRC-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
