# TRC-05 — Conciliar orçamento, crédito e mora por contrato

[Etapa 10 · Fechar a economia e a transmissão de patrimônio](<../../../ROADMAP.md#trc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 077 de 136.
- **Pré-requisito** — [TRC-04](<TRC-04.md>) integrada e comprovada.
- **Branch** — `feat/trc-05-budget-household-credit`.
- **Título do PR** — `feat(trc): budget household credit`.
- **Área prevista** — `kernels/ledger`, `kernels/market`, `kernels/rights`.

## Trabalho anterior

**O que já foi feito.** A [regressão de crédito](<../../evaluation/2026-12-27-legacy-comparison.md#crédito>) passou a recusar o desembolso em data diferente da combinada. A vila também distingue a recusa por falta de fundos da mora em dívida efetiva.

**O que falta.** Revalidar `credit` na RTX. Testar saldos insuficientes, pagamento parcial, reabertura e reapresentação de comprovante. Conciliar credor e devedor em cada vencimento. Esta ficha permanece na [fila nativa](<../../../ROADMAP.md#dag>) e exige os próprios testes e recibo.

## História e escopo

Quem acompanha uma família precisa conferir de onde veio cada bem, quem tinha direito de usá-lo e por que o saldo mudou.

- **Entrada** — Renda disponível, despesas comprometidas, contratos, parcelas e juros acumulados.
- **Entrega** — Balanço familiar com dívida discriminada por contraparte, data e origem.
- **Referências** — [Lançamentos](<../../engineering/village-ledgers.md>) · [Direitos](<../../engineering/village-rights.md>) · [Crédito](<../../engineering/village-credit.md>).

## Funcionamento

Reservar renda para necessidades, moradia, poupança e lazer. Registrar proposta, desembolso, parcelas, juros inteiros, vencimento, atraso e renegociação por contrato. Aplicar pagamento parcial sem transferir saldo entre credores. Revalidar elegibilidade financeira das decisões pessoais.

## Testes obrigatórios

1. Vencer duas dívidas com caixa para apenas uma e verificar a prioridade.
2. Pagar parcela parcial, reabrir e conferir saldo e resto do cálculo.
3. Reapresentar recibo já liquidado ou de outro contrato e rejeitar nova baixa.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Saldo do credor e do devedor reconciliam principal, encargos e pagamentos em cada vencimento.
- [ ] Nenhuma despesa comprometida é contada duas vezes e a mora não cria recursos fictícios.
- [ ] Um comprovante pertencente a outro contrato conserva inalterados os dois saldos e gera recusa identificável.

## Evidência e retomada

Anexar fluxo diário do lar e razão bilateral. Localizar a primeira parcela divergente antes de recalcular o restante.

**Bloqueio.** Qualquer pendência em `TRC-05` impede [TRC-06](<TRC-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
