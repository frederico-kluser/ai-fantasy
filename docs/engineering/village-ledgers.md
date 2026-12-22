# Livros de recursos, moeda e obrigações da vila

> **LAR-04 · 2026-12-19.** Fixa os livros de estoque, moeda e obrigações
> financeiras da vila: unidades inteiras, lançamentos com origem e destino,
> reservas, liquidação parcial, primeiro empréstimo com vencimento de TEM-01,
> chaves de operação e consulta de saldo por conta, pessoa ou família. O
> contrato observável está no
> [contrato da vila](<../architecture/village.md>) §3.4 e §4.2; a decisão
> estrutural está no [ADR 0043](<../architecture/adr/0043-village-ledgers.md>).
> O módulo fica em `packages/engine/src/village/ledger*.ts` e é exportado por
> `@ai-fantasy/engine`. A evidência está na
> [verificação dos livros](<../evaluation/2026-12-19-lar-04-village-ledgers.md>)
> e o caso reproduzível em
> [eval/village/ledgers](<../../eval/village/ledgers/README.md>).

## 1. Escopo e autoridade

O livro registra o que cada conta da vila tem em cada recurso, de onde cada
unidade veio e para onde foi, quanto de um recurso está reservado, e a dívida
e o direito de cada obrigação financeira. Também guarda o recibo idempotente de
cada operação. As operações são funções puras sobre inteiros: não leem relógio,
arquivo, rede ou modelo, e não chamam sorteio. Toda entrada externa passa por
esquema estrito ou validação de campos antes de qualquer efeito.

Não entram nesta etapa o mercado completo, preços e lances (ECO-04), a
produção com receita e insumos (ECO-02), juros, mora, renegociação, perdão e
cobrança (ECO-06), a sucessão patrimonial e a herança (ECO-07/ECO-08), a
apropriação de tempo e renda (LAR-06), a interface e a persistência (ARQ-02).
O caso é o doméstico de duas famílias de LAR-01.

**Sinal de bloqueio.** Recurso criado sem origem ou débito duplicado.
**Retomada.** Descartar o lote candidato, preservar o estado anterior, localizar
a operação e o vínculo e repetir o caso afetado com a evidência anexada.

## 2. Unidades, contas e estado

Toda quantidade é um inteiro seguro positivo (`amount`, `quantity`, `principal`
e `outstanding`). Um recurso é uma espécie inteira e indivisível declarada com
um `ResourceId` e um `kind` fechado:

- `CURRENCY` é moeda de conta, usada em saldos, empréstimos e pagamentos;
- `GOODS` é estoque físico, como alimento.

Uma conta (`AccountId`) pertence a um titular (`LedgerHolder`), que é um
morador (`RESIDENT`) ou uma família (`HOUSEHOLD`). Uma pessoa ou família pode
ter mais de uma conta; `holderBalances` soma as contas do titular por recurso.
Cada saldo é um par `(account, resource)` não negativo; par ausente vale zero.
Os ids e instantes usam o perfil u32 de TEM-04 (`TRANSACTION_INT_MAX =
4.294.967.295`); o estado registra `nextEntry`, `nextObligation` e
`nextReservation`, contadores que só avançam.

O estado fechado `VillageLedger` (`LEDGER_FORMAT_VERSION = 1`) tem:

| Campo | Conteúdo |
| --- | --- |
| `calendar` | Conjunto de calendário de TEM-01, usado para resolver o vencimento no instante da contratação. |
| `instant` | Último instante fechado do livro; um lote pode repetir ou avançar, nunca voltar. |
| `accounts`, `resources` | Contas com titular e recursos com espécie, em ordem canônica e sem repetição. |
| `balances` | Saldos positivos por conta e recurso, em ordem de conta e recurso. |
| `reservations` | Reservas ativas de estoque, com id, conta, recurso, quantidade e operação que as criou. |
| `obligations` | Obrigações com devedor, credor, recurso, principal, saldo em aberto, abertura e `Deadline` de TEM-01. |
| `entries` | Razão de lançamentos em ordem de id, com origem, destino, recurso, valor, obrigação e operação. |
| `receipts` | Recibos de operação em ordem de operação e hash de conteúdo. |

O livro abre por `createVillageLedger(foundation, opening)`: a fundação de
LAR-01 fornece o calendário e as identidades; o documento
`VillageLedgerFoundation` declara contas, recursos e saldos de abertura. Os
titulares precisam existir no registro de identidades, e cada saldo de abertura
gera um lançamento `OPENING` com origem `FOUNDATION` no instante zero. Um
documento com conta, recurso, titular ou ordem inválida devolve
`INVALID_LEDGER_FOUNDATION`; versão desconhecida devolve
`UNSUPPORTED_LEDGER_VERSION`.

## 3. Lançamentos, origens e destinos

Cada movimentação de valor é um lançamento de partidas dobradas: tem uma
origem (`from`), um destino (`to`), um recurso, um valor positivo e uma
operação. A parte pode ser uma conta (`ACCOUNT`), uma origem externa (`SOURCE`)
ou um destino externo (`SINK`). O vocabulário fechado de lançamentos é:

| `kind` | Origem | Destino | Efeito |
| --- | --- | --- | --- |
| `OPENING` | origem `FOUNDATION` | conta | Saldo inicial declarado pela fundação. |
| `PRODUCTION` | origem `PRODUCTION` | conta | Unidades produzidas entram na conta com origem explícita. |
| `LOSS` | conta | destino `LOSS` | Unidades saem da conta para perda; só o saldo livre pode sair. |
| `TRANSFER` | conta | conta | Transferência doméstica entre contas do mesmo recurso. |
| `LOAN` | conta do credor | conta do devedor | Empréstimo de moeda existente e criação da obrigação. |
| `PAYMENT` | conta do devedor | conta do credor | Pagamento parcial ou final imputado à obrigação. |
| `CHARGE` | conta do devedor | conta do credor | Encargo nominal de ECO-06, sem transferência de caixa. |
| `FORGIVENESS` | conta do credor | conta do devedor | Perdão nominal bilateral de ECO-06, sem transferência de caixa. |

O livro não tem operação que altere um saldo sem origem: toda entrada vem de
`FOUNDATION`, `PRODUCTION` ou de outra conta, e toda saída vai para outra
conta, `LOSS` ou o pagamento de uma obrigação. O saldo de um recurso fecha por
fonte:

```text
total(recurso) = fontes externas (FOUNDATION + PRODUCTION − LOSS)
```

Transferências, empréstimos e pagamentos são internos e não mudam o total do
recurso. `resourceLedger(ledger)` devolve, por recurso, as contas e seus
saldos, as origens e os destinos com seus totais, `total`, `externalIn`,
`externalOut` e `closes`. `ledgerReport` reúne também as obrigações por moeda;
`checkVillageLedger` confere a ordenação, as referências, as reservas dentro do
saldo, o vencimento de cada obrigação, a reprodução dos saldos e obrigações
pelos lançamentos e a coerência dos recibos. Consumo como destino próprio,
insumos e preços pertencem às tarefas econômicas seguintes.

## 4. Reservas e disponibilidade

Para um saldo `X` de um recurso numa conta e reservas ativas `R`:

```text
0 ≤ R ≤ X          livre = X − R
```

`RESERVE` cria uma reserva de uma quantidade positiva do recurso da conta e
devolve seu id no recibo; `RELEASE` reduz ou cancela uma reserva existente.
Uma reserva muda a disponibilidade sem mover saldo nem criar caixa. Toda saída
de saldo (perda, transferência, empréstimo e pagamento) confere primeiro o
saldo total e depois o saldo livre. Uma perda que alcança quantidade reservada
é recusada com `INSUFFICIENT_FREE`, informando o valor pedido, o livre, o
reservado e a conta. A reserva não é cancelada nem reduzida implicitamente:
quem perdeu o alimento reservado precisa liberar ou reduzir a reserva por uma
ordem explícita antes de registrar a perda. Reservas de vaga com intervalo
`[start, end)` e arbitragem entre pedidos pertencem a TEM-04 e às tarefas de
agenda; nesta etapa a reserva de estoque é uma quantidade da conta e do
recurso, sem prazo.

## 5. Empréstimo, vencimento e liquidação parcial

O primeiro empréstimo é uma ordem `LOAN` com credor, devedor, recurso de
espécie `CURRENCY`, valor positivo, fato de criação e data civil de
vencimento. O empréstimo transfere caixa existente: o credor precisa do saldo
livre e o devedor recebe o mesmo valor; nenhuma unidade é criada. O recurso
precisa ser `CURRENCY`; credor e devedor são distintos. O fato de criação
identifica o vencimento e não pode ser reutilizado por outra obrigação
(`DUPLICATE_DEADLINE`).

No instante da contratação, `contractDeadline` de TEM-01 resolve a data pelo
calendário então vigente e grava no `Deadline` da obrigação a versão da regra,
a data civil e o instante absoluto do início do dia devido. Uma reforma
posterior do calendário não move esse vencimento. Uma data inexistente ou
anterior à contratação recusa a ordem com `INVALID_DEADLINE` e o erro de tempo.

A obrigação nasce com `principal = outstanding = valor`: o saldo em aberto é,
por construção, a dívida do devedor e o direito do credor (`A = D`). O
lançamento `LOAN` liga a obrigação ao crédito da conta do devedor e ao débito
da conta do credor. Um pagamento é sempre feito pelo devedor indicado, com
valor positivo, e é imputado à obrigação:

- valor menor que o saldo em aberto é liquidação parcial: `outstanding`
  diminui e os caixas mudam na mesma quantia;
- valor igual ao saldo quita a obrigação;
- valor maior é `OVERPAYMENT` e pagamento de obrigação já quitada é
  `OBLIGATION_SETTLED`, ambos sem efeito.

O livro da obrigação (`obligationLedger`) devolve a obrigação, `debt`, `right`
e todos os lançamentos ligados a ela. Para empréstimos avulsos, o prazo
é o `Deadline` original. O [perfil de crédito de ECO-06](<village-credit.md>)
preserva esse prazo para a prova de origem e mantém os prazos vigentes
no diário de prestações. Cada obrigação protegida inclui `credit`, com
a marca dos termos, as parcelas de principal, os encargos previstos e a
reserva integral quando houver. Esse conteúdo participa do recibo de
abertura. As obrigações avulsas preservam a forma de LAR-04.

O serviço de crédito registra cada `PAYMENT`, `CHARGE` ou `FORGIVENESS`
da obrigação protegida com `allocation` para a prestação e a parcela
de encargos. Seu recibo inclui essa alocação. A conferência do livro
reproduz os saldos e a retenção da garantia. Uma ordem comum de
pagamento protegido ou liberação antecipada retorna `INVALID_INPUT`
antes de aplicar o lote. Os dois lançamentos nominais são internos ao
serviço, sem ordem pública equivalente.

## 6. Chaves de operação e recibos

As ordens de um lote são `PRODUCTION`, `LOSS`, `TRANSFER`, `RESERVE`,
`RELEASE`, `LOAN` e `PAYMENT`, cada uma com `operationId` inteiro do perfil
u32. Cada ordem recebe um hash de conteúdo FNV-1a de 64 bits sobre seus campos
canônicos, sem o id (o mesmo `hashState` de TEM-04). O recibo guarda
`operationId`, `contentHash`, `kind`, `status`, `instant`, os ids de
lançamentos, a obrigação, a reserva e o conflito.

| Situação | Resultado |
| --- | --- |
| Mesmo `operationId` e mesmo conteúdo já registrado | Devolve o recibo anterior em `replayed`, sem efeito, lançamento ou recibo novo. |
| Mesmo `operationId` e conteúdo diferente | Emite recibo `CONFLICT` com `OPERATION_CONFLICT` e o hash anterior, sem aplicar efeito. |
| Conteúdo idêntico repetido no lote | É deduplicado e processado uma vez. |
| Dois conteúdos diferentes para um id novo no mesmo lote | Ambos recebem `CONFLICT`; nenhum é aplicado, em qualquer ordem de entrada. |
| Ordem recusada por conflito esperado | Emite recibo `REFUSED` com o conflito nomeado e não cria efeito. A recusa também é reaplicável. |
| Ordem estruturalmente inválida | Aborta o lote com `INVALID_INPUT`; o estado anterior fica intacto. |

Os recibos ficam ordenados por `operationId` e `contentHash`. As ordens novas
de um lote são aplicadas em ordem crescente de `operationId`; a ordem da lista
de entrada não escolhe vencedor. Um lote estruturalmente inválido — instante
inválido, ordem malformada ou contador esgotado — devolve o diagnóstico e
preserva o estado anterior por inteiro. Cada operação de valor aplicada gera
seu lançamento com `operationId`; os lançamentos `OPENING` usam `operationId`
nulo, e reservas e liberações aplicadas têm recibo sem lançamento. O recibo
`APPLIED` referencia exatamente os lançamentos que produziu.
No perfil v1, cada operação de valor aplicada produz um único lançamento.
Sua posição `line` na operação é zero. O `id` identifica o lançamento no livro
inteiro. Aberturas usam posição nula. A validação recusa posições que
não possam ser reproduzidas pela operação correspondente.

## 7. Consultas públicas

- `balanceOf(ledger, account, resource)`, `reservedOf` e `freeBalanceOf` leem
  um saldo, a reserva e o saldo livre; par ausente vale zero.
- `holderBalances(ledger, holder)` soma as contas de um morador ou família por
  recurso e devolve `{ resource, amount, reserved, free }`.
- `accountLedger(ledger, account)` devolve o livro da conta com saldos,
  lançamentos e obrigações; conta desconhecida devolve `null`.
- `obligationLedger(ledger, obligation)` devolve a obrigação, `debt`, `right` e
  seus lançamentos; obrigação desconhecida devolve `null`.
- `resourceLedger(ledger)` devolve o razão de cada recurso com contas, origens,
  destinos e fechamento; `ledgerReport` reúne recursos, obrigações e
  `closes`.
- `checkVillageLedger(ledger)` valida o estado fechado inteiro;
  `parseVillageLedger(raw)` aplica o esquema estrito e depois a conferência
  semântica. `parseVillageLedgerFoundation(raw)` valida o documento de
  abertura.

## 8. Prova de mesa e caso doméstico

O caso de [eval/village/ledgers](<../../eval/village/ledgers/README.md>) usa as
duas famílias de LAR-01. A abertura tem a família 0 com 20 de moeda e 10 de
alimento e a família 1 com 130 de moeda. O primeiro empréstimo de 130 com
vencimento no dia 16 do mês 1 (instante 1.296.000) deixa os caixas em 150 e 0
e dívida e direito em 130. O pagamento parcial de 60 deixa os caixas em 90 e
60 e dívida e direito em 70.

Reaplicar o mesmo recibo de 60 devolve o recibo anterior e mantém 90, 60 e 70.
Reusar a chave com valor 50 devolve `CONFLICT` (`OPERATION_CONFLICT`) e mantém
os mesmos valores. Só comparar o total de moeda (150) deixaria passar uma
segunda baixa, que levaria a 30, 120 e dívida 10; por isso o aceite confere
saldo, obrigação e identidade da operação. Com 70 em aberto, dois pagamentos
simultâneos de 70 no mesmo instante aplicam o de menor `operationId` e recusam
o outro como `OBLIGATION_SETTLED`; os caixas fecham em 20 e 130 e a dívida em
zero.

No alimento, reservar 4 dos 10 deixa 6 livres; a perda de 8 é recusada com
`INSUFFICIENT_FREE` (`available: 6`, `reserved: 4`). Depois de liberar a
reserva, a perda de 8 se aplica, a produção de 5 entra por `PRODUCTION` e o
recurso fecha em 7 = 10 + 5 − 8, com as origens `FOUNDATION` e `PRODUCTION` e o
destino `LOSS`. O relatório de recursos e a conferência aceitam o estado.

## 9. Esquemas e fronteira

`villageLedgerFoundationSchema` e `villageLedgerSchema` são estritos:
campo desconhecido, texto de apresentação, valor não inteiro ou id fora do
perfil são recusados antes da conferência semântica. Versão desconhecida é
`UNSUPPORTED_LEDGER_VERSION`; forma inválida é `INVALID_LEDGER_FOUNDATION` ou
`INVALID_LEDGER`, e a conferência semântica devolve o primeiro campo quebrado.
O estado fechado não guarda nomes, descrições ou prosa; `holder` é uma
referência tipada ao morador ou domicílio. A gravação e a leitura de arquivo
pertencem a ARQ-02/ARQ-03 e ao servidor; aqui os esquemas são o portão.

## 10. Decisões locais e reuso

- **Tempo e vencimento.** O vencimento usa `contractDeadline` e o `Deadline`
  de TEM-01; o livro guarda o registro resolvido, e não recalcula a data em
  cada consulta. O instante do livro aceita o perfil u32 de TEM-04.
- **Chaves de operação.** A idempotência, o hash de conteúdo FNV-1a de 64 bits,
  o recibo de conflito e o recibo de recusa seguem o contrato de TEM-04. O
  redutor de transações não foi embutido como estado do livro: `TransactionState`
  tem um saldo por conta e reservas por capacidade, enquanto o livro precisa de
  saldos por conta e recurso, reservas de estoque, obrigações com liquidação
  parcial e origens de lançamento. O livro é a camada contábil que consome
  ordens já arbitradas; a arbitragem de propostas concorrentes do mercado pode
  usar TEM-04 e entregar as ordens vencedoras com suas chaves.
- **Reserva.** A reserva de LAR-04 é uma quantidade bloqueada na conta e no
  recurso, sem intervalo de tempo. Intervalos `[start, end)`, vaga e disputa
  por capacidade continuam no contrato de TEM-04 e nas tarefas de tempo.
- **Ordem do lote.** Ordens novas são aplicadas por `operationId` crescente.
  Não há sorteio de desempate nesta etapa; sorteios e prioridades pertencem aos
  pedidos que precedem o livro. A inversão da lista de entrada produz o mesmo
  estado e os mesmos recibos.
- **Contas.** O livro aceita contas de moradores e de famílias no mesmo
  estado. A conta não tem saldo negativo; créditos que estourariam o inteiro
  seguro devolvem `AMOUNT_OVERFLOW`.
- **Fronteira.** Mercado, preços, escambo, herança, sucessão, juros, mora,
  renegociação, perdão, consumo e impostos ficam fora; o caso doméstico cobre
  só o necessário ao empréstimo, pagamento, reserva, perda e produção.

## 11. Testes, cenários e reprodução

`packages/engine/src/village/ledger.test.ts` cobre o empréstimo de 130 com
vencimento de TEM-01, o pagamento parcial de 60 (90 e 60, dívida e direito 70),
reaplicação do mesmo recibo, conflito de chave com valor 50, dois pagamentos
simultâneos de 70, perda de alimento reservado, produção e perda com
fechamento por recurso e fonte, consultas por família e por conta, ida e volta
por JSON e recusa de abertura inválida ou de versão desconhecida.
`scripts/eval/village-ledgers.test.ts` repete o caso reproduzível do diretório
`eval/village/ledgers`. Os cenários extras estão na seção LAR-04 do
[backlog de cenários](<test-backlog.md>).

```text
npx vitest run --project engine src/village/ledger.test.ts
npx vitest run --project engine src/village src/index.test.ts
npx vitest run --project scripts scripts/eval/village-ledgers.test.ts
node scripts/eval/village-ledgers.ts
npm run lint
npm run typecheck
npm run coverage
npm run docs:lint
```

## 12. Limites e reversão

**Limites.** O livro não tem preços, ofertas, lances, taxas, salários, juros,
mora, renegociação, perdão, herança, sucessão, impostos, consumo como destino
próprio nem produção com insumos. Reservas não têm prazo nem disputa; ordens
simultâneas são ordenadas por `operationId` e não por sorteio. Há suporte a
vários recursos e a mais de uma moeda no mesmo livro, mas sem câmbio; cada
obrigação é denominada em um recurso `CURRENCY`. O estado não persiste em
arquivo, não tem rota e não altera a fundação de LAR-01. O custo de um lote é
linear no número de ordens, lançamentos e recibos; índices e medição de
campanhas longas pertencem a VIL-03/ECO-09.

**Reversão.** Retirar `ledger*.ts`, suas exportações, testes, o caso em
`eval/village/ledgers` e a documentação não migra fundações, sessões ou
campanhas, porque nenhum estado de livro foi persistido nesta etapa. Estados
gravados por versões futuras devem ser lidos pela sua versão; versão
desconhecida é recusa tipada, nunca leitura permissiva.

## 13. Referências

- [Contrato observável da vila](<../architecture/village.md>), §3.4, §4.2 e §8.
- [ADR 0033](<../architecture/adr/0033-village-and-world.md>),
  [ADR 0034](<../architecture/adr/0034-village-civil-time-and-identities.md>),
  [ADR 0037](<../architecture/adr/0037-village-transactions.md>),
  [ADR 0040](<../architecture/adr/0040-village-foundation-and-households.md>) e
  [ADR 0043](<../architecture/adr/0043-village-ledgers.md>).
- [Transações da vila](<village-transactions.md>), [tempo civil](<village-time.md>)
  e [fundação da vila](<village-foundation.md>).
- [Pesquisa, R10](<../studies/AI-Fantasy-Pesquisa.md#r10--estoques-poder-de-compra-e-controle-do-moinho>)
  e [síntese da pesquisa](<../planning/research-findings.md>).
- [Verificação dos livros](<../evaluation/2026-12-19-lar-04-village-ledgers.md>)
  e [caso doméstico](<../../eval/village/ledgers/README.md>).
