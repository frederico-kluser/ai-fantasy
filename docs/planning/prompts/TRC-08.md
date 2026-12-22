# TRC-08 — Auditar dez anos de economia doméstica

[Etapa 10 · Fechar a economia e a transmissão de patrimônio](<../../../ROADMAP.md#trc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 080 de 136.
- **Pré-requisito** — [TRC-07](<TRC-07.md>) integrada e comprovada.
- **Branch** — `test/trc-08-reconcile-household-decade`.
- **Título do PR** — `test(trc): reconcile household decade`.
- **Área prevista** — `kernels/ledger`, `kernels/market`, `kernels/rights`.

## História e escopo

Quem acompanha uma família precisa conferir de onde veio cada bem, quem tinha direito de usá-lo e por que o saldo mudou.

- **Entrada** — Dois lares de controle, registros do moinho e dez anos de efeitos econômicos.
- **Entrega** — Auditoria de cada fechamento por conta, unidade, bem e obrigação.
- **Referências** — [Lançamentos](<../../engineering/village-ledgers.md>) · [Direitos](<../../engineering/village-rights.md>) · [Crédito](<../../engineering/village-credit.md>).

## Funcionamento

Combinar duas famílias, preço variável, dívida, oficina, propriedade onerada e sucessão. Fechar os livros em intervalos mensais e reconstituir um período pelos fatos autorizados. Repetir o controle de primeiro mês e parada no dia 15 com o conjunto econômico completo.

## Testes obrigatórios

1. Conferir os 120 fechamentos de cada família e de suas contrapartes.
2. Interromper na transferência de propriedade e retomar antes do pagamento.
3. Remover um recibo em uma cópia e identificar o primeiro saldo impossível.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Zero diferença inexplicada em moeda, massa, jornada, estoque ou título nos 240 fechamentos familiares.
- [ ] O caso adulterado é detectado na primeira conta afetada e a retomada íntegra coincide com o percurso direto.
- [ ] A retirada intencional do recibo é localizada no primeiro fechamento incorreto, antes de qualquer saldo compensatório.

## Evidência e retomada

Publicar livros, recortes históricos e diagnóstico de adulteração. Reabrir a primeira operação responsável, sem lançar compensação artificial.

**Bloqueio.** Qualquer pendência em `TRC-08` impede [ORG-01](<ORG-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
