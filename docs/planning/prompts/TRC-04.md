# TRC-04 — Formar preços e liquidar ofertas concorrentes

[Etapa 10 · Fechar a economia e a transmissão de patrimônio](<../../../ROADMAP.md#trc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 076 de 136.
- **Pré-requisito** — [TRC-03](<TRC-03.md>) integrada e comprovada.
- **Branch** — `feat/trc-04-clear-local-markets`.
- **Título do PR** — `feat(trc): clear local markets`.
- **Área prevista** — `kernels/ledger`, `kernels/market`, `kernels/rights`.

## História e escopo

Quem acompanha uma família precisa conferir de onde veio cada bem, quem tinha direito de usá-lo e por que o saldo mudou.

- **Entrada** — Livro de ordens com preço limite, volume, prazo e qualidade por bem.
- **Entrega** — Negócios liquidados, sobras, preço observado e classificação de mercados sem transação.
- **Referências** — [Lançamentos](<../../engineering/village-ledgers.md>) · [Direitos](<../../engineering/village-rights.md>) · [Crédito](<../../engineering/village-credit.md>).

## Funcionamento

Construir ordens explícitas com limite de preço, quantidade, validade e qualidade. Agrupar por mercado e unidade e ordenar por regra publicada. Reservar bens e caixa antes de liquidar. Distinguir mercado sem negócio de transação a preço zero.

## Testes obrigatórios

1. Cruzar compra de 5 com venda de 3 a preço admissível e preservar a sobra de 2.
2. Inverter propostas empatadas e repetir com a mesma chave de desempate.
3. Expirar uma ordem no instante da negociação e impedir o débito.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Toda transação satisfaz os dois limites e o volume liquidado de compra e venda coincide.
- [ ] A soma de moeda é conservada após taxas declaradas. Ausência de preço continua ausente.
- [ ] Uma compra de cinco unidades que recebe três conserva apenas duas pendentes até novo negócio ou expiração.

## Evidência e retomada

Publicar livro de ordens e sequência de liquidação. Em diferença por ordem, rever chave total e reserva simultânea.

**Bloqueio.** Qualquer pendência em `TRC-04` impede [TRC-05](<TRC-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
