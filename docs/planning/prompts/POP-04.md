# POP-04 — Abrir livros de bens e saldos iniciais

[Etapa 05 · Fundar uma vila que funciona sozinha](<../../../ROADMAP.md#pop>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 036 de 136.
- **Pré-requisito** — [POP-03](<POP-03.md>) integrada e comprovada.
- **Branch** — `feat/pop-04-endow-household-ledgers`.
- **Título do PR** — `feat(pop): endow household ledgers`.
- **Área prevista** — `kernels/foundation`, `kernels/households`, `crates/world-schema`.

## Trabalho anterior

**O que já foi feito.** O [#176](<../../evaluation/2026-12-27-legacy-comparison.md#correção>) conserva a recusa do credor sem fundos e a dívida não liquidada no vencimento. Há vetores de [cotas personalizadas](<../../../eval/native/village-quotas.txt>).

**O que falta.** Executar `check_village` e `check_quotas` na RTX. Conferir 64 receitas aceitas, 12 recusas e 46 continuações. Vincular cada saldo ao livro de abertura e cada bem à sua origem. Esta ficha permanece na [fila nativa](<../../../ROADMAP.md#dag>) e exige os próprios testes e recibo.

## História e escopo

Quem recebe um mundo precisa encontrar pessoas com história, lugar, vínculos e meios para viver desde a primeira revisão.

- **Entrada** — Censo, recursos de origem, locais produtivos e dotação solicitada por lar.
- **Entrega** — Livro de abertura conferível até a origem de cada lote e peça individual.
- **Referências** — [Fundação](<../../engineering/village-foundation.md>) · [Contatos](<../../engineering/village-contacts.md>) · [Primeiro mês](<../../engineering/village-first-month.md>).

## Funcionamento

Emitir lançamentos de origem explícita para moeda, alimentos, ferramentas e locais de trabalho. Escolher uma unidade mínima por bem. Separar quantidades divisíveis de objetos únicos. Reservar recursos naturais necessários sem criar uma segunda cópia do estoque.

## Testes obrigatórios

1. Dividir 13 sacas em dois lares e um depósito e reconciliar 13.
2. Registrar duas origens para a mesma ferramenta e rejeitar a candidata.
3. Gerar um lar sem caixa e distinguir saldo zero de conta inexistente.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] A soma inicial por unidade coincide com as fontes e cada objeto único tem uma única origem.
- [ ] Reabrir o livro de fundação pelos recibos reproduz titulares e saldos sem consultar o gerador.
- [ ] Os três destinos do lote de 13 unidades podem ser auditados individualmente sem saldo residual.

## Evidência e retomada

Anexar partidas e inventário material. Localizar a emissão duplicada ou sem contrapartida antes do primeiro uso.

**Bloqueio.** Qualquer pendência em `POP-04` impede [POP-05](<POP-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
