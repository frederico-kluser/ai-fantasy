# TRC-03 — Contratar, medir jornada e remunerar

[Etapa 10 · Fechar a economia e a transmissão de patrimônio](<../../../ROADMAP.md#trc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 075 de 136.
- **Pré-requisito** — [TRC-02](<TRC-02.md>) integrada e comprovada.
- **Branch** — `feat/trc-03-settle-work-contracts`.
- **Título do PR** — `feat(trc): settle work contracts`.
- **Área prevista** — `kernels/ledger`, `kernels/market`, `kernels/rights`.

## História e escopo

Quem acompanha uma família precisa conferir de onde veio cada bem, quem tinha direito de usá-lo e por que o saldo mudou.

- **Entrada** — Oferta, aceite, jornada registrada, caixa do empregador e data de vencimento.
- **Entrega** — Folha conciliada com pagamento, saldo a receber e motivo de interrupção.
- **Referências** — [Lançamentos](<../../engineering/village-ledgers.md>) · [Direitos](<../../engineering/village-rights.md>) · [Crédito](<../../engineering/village-credit.md>).

## Funcionamento

Registrar oferta, qualificação, aceite, local da prestação, pagamento por trecho e vencimento. Verificar exclusividade de tempo, capacidade produtiva e saldo. Separar obrigação vencida de pagamento realizado. Preservar trabalho já prestado quando o empregador muda.

## Testes obrigatórios

1. Cumprir 3 de 5 horas a 7 unidades e reconhecer 21 devidos.
2. Disponibilizar apenas 13 em caixa e registrar os 8 restantes conforme o contrato.
3. Transferir a oficina antes do vencimento preservando a obrigação anterior.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Tempo pago mais tempo devido corresponde à prestação reconhecida sob a tarifa válida.
- [ ] Cada pagamento tem origem, destinatário e uma única baixa. Falta de saldo não apaga a dívida.
- [ ] A prestação de 21 com pagamento de 13 deixa obrigação de oito na data correta e sob a contraparte original.

## Evidência e retomada

Anexar contrato, ponto e recibos por trecho. Corrigir o vínculo entre evento de trabalho e obrigação.

**Bloqueio.** Qualquer pendência em `TRC-03` impede [TRC-04](<TRC-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
