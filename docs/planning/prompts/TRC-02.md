# TRC-02 — Converter insumos e tempo em produção

[Etapa 10 · Fechar a economia e a transmissão de patrimônio](<../../../ROADMAP.md#trc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 074 de 136.
- **Pré-requisito** — [TRC-01](<TRC-01.md>) integrada e comprovada.
- **Branch** — `feat/trc-02-account-for-production`.
- **Título do PR** — `feat(trc): account for production`.
- **Área prevista** — `kernels/ledger`, `kernels/market`, `kernels/rights`.

## História e escopo

Quem acompanha uma família precisa conferir de onde veio cada bem, quem tinha direito de usá-lo e por que o saldo mudou.

- **Entrada** — Receita produtiva, trabalhadores habilitados, duração e insumos reservados.
- **Entrega** — Lote de produção com custos, saídas úteis, resíduos e material ainda em processo.
- **Referências** — [Lançamentos](<../../engineering/village-ledgers.md>) · [Direitos](<../../engineering/village-rights.md>) · [Crédito](<../../engineering/village-credit.md>).

## Funcionamento

Modelar receita, qualificação, capacidade, ferramenta e duração. Reservar insumos e jornada, aplicar rendimento inteiro, destinar resíduos e contabilizar desgaste. Fechar lotes parciais no corte da operação. Separar prática de aprendizado de produção vendável.

## Testes obrigatórios

1. Moer 10 kg gerando 8 kg de farinha, 1 de farelo e 1 de perda no perfil de controle.
2. Interromper antes da conclusão e registrar material ainda em processo.
3. Exigir ferramenta ocupada e impedir produção simultânea incompatível.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada lote fecha massa e tempo, com perda declarada, inclusive após restauração intermediária.
- [ ] Nenhuma produção aparece antes da conclusão apropriada e nenhum treino usa insumos gratuitos.
- [ ] No lote de controle, oito quilos de farinha, um de farelo e um de perda reconciliam dez quilos de grão.

## Evidência e retomada

Entregar ficha de receita e balanço de um turno. Examinar arredondamento e reservas se sobrar diferença.

**Bloqueio.** Qualquer pendência em `TRC-02` impede [TRC-03](<TRC-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
