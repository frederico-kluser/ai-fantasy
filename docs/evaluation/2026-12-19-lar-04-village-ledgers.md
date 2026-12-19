# Verificação dos livros de recursos, moeda e obrigações da vila

**2026-12-19 · LAR-04.** Relatório dos livros de estoque, moeda, reservas e
obrigações financeiras da vila, das chaves de operação e do caso doméstico de
duas famílias. A especificação é
[livros da vila](<../engineering/village-ledgers.md>); o ADR,
[0043](<../architecture/adr/0043-village-ledgers.md>). Nenhum caso depende de
rede, chave, relógio real ou modelo.

## Resultado

O [PR #109](<https://github.com/frederico-kluser/ai-fantasy/pull/109>) entrega
`createVillageLedger`, `runLedgerOrders`, `checkVillageLedger`,
`parseVillageLedgerFoundation`, `parseVillageLedger`, `villageLedgerFoundationSchema`,
`villageLedgerSchema`, `balanceOf`, `reservedOf`, `freeBalanceOf`,
`holderBalances`, `accountLedger`, `obligationLedger`, `resourceLedger`,
`ledgerReport` e os tipos, constantes e vocabulários fechados do livro,
exportados por `@ai-fantasy/engine`. O teste do ponto de entrada confere a lista
completa da API pública. O módulo fica em `packages/engine/src/village/ledger*.ts`.

O caso [eval/village/ledgers](<../../eval/village/ledgers/README.md>) lê a
fundação de duas famílias de LAR-01 e a abertura `domestic.json`. O script
`node scripts/eval/village-ledgers.ts` imprime a observação reproduzível;
`scripts/eval/village-ledgers.test.ts` a confere. A branch foi sincronizada com
a `main` por merge, preservando ARQ-02 (ADR 0041), LAR-02 (ADR 0042), VID-01
(ADR 0044) e a numeração 0043.

Os testes novos passam: `ledger.test.ts` tem 12 testes e o cenário em
`scripts/eval/village-ledgers.test.ts` tem 7. `npx vitest run --project engine
src/village src/index.test.ts` passa com 222 testes em 16 arquivos (incluindo
as suítes já integradas de LAR-02 e VID-01); `npm test` passa com 4.128 testes
em 235 arquivos. `npm run coverage` mediu 90,58% de linhas, 77,79% de ramos,
93,06% de funções e 87,83% de instruções; o `coverage:diff` mediu 88,88% das
linhas novas (1.024 de 1.152; mínimo 60%). O `npm test` padrão teve um timeout
transitório no teste de entrada do site sob carga paralela; o arquivo passou
isolado e a suíte completa passou com `--maxWorkers 4`.
`npm run lint`, `npm run typecheck`, `npm run docs:lint`, `npm run governance`
e `npm run licenses` passaram na mesma árvore. O `oss-gate.sh push --scan-only`
passou sem segredos.

## Casos pedidos

| Caso pedido | Entrada sintética | Resultado verificado |
| --- | --- | --- |
| Pagamento parcial | Empréstimo de 130 da família 1 (caixa 130) à família 0 (caixa 20); pagamento de 60 | Caixas 90 e 60, dívida e direito 70; lançamentos `LOAN` e `PAYMENT` ligados à obrigação 0. |
| Dois pagamentos simultâneos do saldo final | Obrigação com 70 em aberto; duas ordens de 70 no mesmo instante, em ordem de entrada invertida | A de menor `operationId` (10) quita; a outra é `REFUSED` com `OBLIGATION_SETTLED`; caixas 20 e 130, dívida e direito 0; a inversão da lista dá o mesmo estado e os mesmos recibos. |
| Perda de alimento reservado | 10 de alimento, reserva de 4, perda de 8 | Recusa `INSUFFICIENT_FREE` com `available: 6` e `reserved: 4`, saldo e reserva preservados; após `RELEASE` de 4, a perda de 8 se aplica e deixa 2. |
| Repetir o pagamento de 60 e mudar a quantia sob a mesma chave | Reenvio do pagamento de 60 com o mesmo `operationId`; depois o mesmo id com 50 | O reenvio devolve o mesmo recibo em `replayed` e não muda 90, 60 e 70; o valor 50 emite `CONFLICT` com `OPERATION_CONFLICT` e `existingContentHash`, sem mudar saldo nem obrigação. |

## Invariantes verificadas

- **Fechamento por recurso e fonte.** `resourceLedger` mostra a moeda em 150
  com origem `FOUNDATION` 150 e destino `LOSS` 0; o alimento fecha em 7 = 10
  (`FOUNDATION`) + 5 (`PRODUCTION`) − 8 (`LOSS`). `ledgerReport` fecha recursos
  e obrigações; `checkVillageLedger` reproduz cada saldo pelos lançamentos e
  confere `principal − pagamentos = outstanding` de cada obrigação.
- **Origem e destino.** Todo lançamento tem origem e destino; `OPENING` cita
  `FOUNDATION`, `PRODUCTION` cita `PRODUCTION`, `LOSS` cita `LOSS`; não existe
  operação que crie recurso sem origem. A abertura de cada conta é um
  lançamento com `operationId` nulo; operações de valor têm `operationId`.
- **Reserva e saldo livre.** A reserva de 4 mantém o saldo em 10 e reduz o
  livre a 6; toda saída (perda, transferência, empréstimo, pagamento) confere
  o saldo e depois o livre. A reserva não é cancelada implicitamente.
- **Obrigação e vencimento.** O primeiro empréstimo de 130 fixa vencimento no
  dia 16 do mês 1 com `contractDeadline` de TEM-01: data civil
  `{ year: 1, month: 1, day: 16 }` e instante 1.296.000. `debt` e `right` são
  ambos 130, depois 70 e depois 0; o pagamento é sempre do devedor indicado.
- **Chaves de operação.** Mesmo id e mesmo conteúdo devolve o recibo anterior
  em `replayed`; conteúdo diferente gera `CONFLICT`; a recusa também é
  registrada; ordens novas são aplicadas por `operationId` crescente. Um lote
  estruturalmente inválido ou um contador esgotado preserva o estado anterior.
- **Validação externa e determinismo.** O esquema estrito recusa versão
  desconhecida, campo extra e documento malformado; o estado fecha e volta por
  JSON com `parseVillageLedger`; os valores são inteiros e não há relógio,
  aleatoriedade, I/O ou modelo no caminho.
- **Consulta por pessoa ou família.** `holderBalances` da família 0 devolve
  moeda 90 e alimento 10, com reserva e livre; `accountLedger` mostra
  lançamentos e obrigações da conta; `obligationLedger` mostra dívida, direito
  e lançamentos da obrigação.

## Critérios de aceite

- **Saldos fecham por recurso e fonte.** O relatório de recursos e a
  conferência semântica são executados no caso doméstico e em `ledger.test.ts`;
  a moeda fecha em 150 = 150 − 0 e o alimento em 7 = 15 − 8, com as linhas de
  origem e destino detalhadas.
- **Reaplicação de um pagamento preserva saldo e obrigação.** `runLedgerOrders`
  devolve o recibo anterior em `replayed`, sem `issued`, sem lançamento novo e
  com o estado idêntico; os caixas ficam 90 e 60 e a dívida/direito 70, não 10.
- **Caixas finais de 90 e 60, dívida e direito de 70; reenvio legítimo devolve
  o mesmo recibo; chave conflitante é recusada.** O teste de `ledger.test.ts`
  e a observação de `observeVillageLedgers` confirmam caixas `[90, 60]`,
  `debt: 70`, `right: 70`, `replayReturnsSameReceipt: true` e
  `conflictStatus: "CONFLICT"` com `conflictCode: "OPERATION_CONFLICT"` e
  caixas/dívida inalteradas.

## Limites

O livro não implementa mercado completo, preços, lances, câmbio, produção com
insumos, consumo como destino próprio, impostos, salários, juros, mora,
renegociação, perdão, herança ou sucessão patrimonial. Reservas são quantidades
sem intervalo de tempo e ordens simultâneas são ordenadas por `operationId`,
sem sorteio. Há mais de um recurso e possibilidade de mais de uma moeda no
mesmo livro, mas cada obrigação é denominada em um recurso `CURRENCY` e não há
câmbio. O estado não persiste em arquivo, não tem rota e não altera a fundação
de LAR-01; a gravação e a leitura pertencem a ARQ-02/ARQ-03. O caso é sintético
e não mede custo de campanhas longas; índices e a medição de ECO-09 ficam para
as tarefas econômicas. O redutor de TEM-04 não foi embutido como estado do
livro; o perfil de operação, o hash de conteúdo e os recibos seguem seu
contrato, e a arbitragem de propostas concorrentes fica a montante.

Os cenários extras não automatizados estão em `docs/engineering/test-backlog.md`,
seção LAR-04.

## Reprodução

```bash
npx vitest run --project engine src/village/ledger.test.ts
npx vitest run --project engine src/village src/index.test.ts
npx vitest run --project scripts scripts/eval/village-ledgers.test.ts
node scripts/eval/village-ledgers.ts
npm run lint
npm run typecheck
npm test
npm run coverage
npm run coverage:diff
npm run docs:lint
npm run governance
npm run licenses
```
