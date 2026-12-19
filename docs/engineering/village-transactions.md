# Transações atômicas e arbitragem de pedidos da vila

> **TEM-04 · 2026-12-19.** Fixa o redutor puro de transações de um instante da vila, o
> identificador idempotente de operação, a arbitragem de pedidos concorrentes e o registro
> causal. O contrato observável está no [contrato da vila](<../architecture/village.md>) §3.4 e
> §4.2; a decisão estrutural está no
> [ADR 0037](<../architecture/adr/0037-village-transactions.md>). O módulo fica em
> `packages/engine/src/village/transaction*.ts` e é exportado por `@ai-fantasy/engine`. A
> evidência está na [verificação das transações](<../evaluation/2026-12-19-tem-04-village-transactions.md>).

## 1. Escopo e autoridade

O redutor resolve **um instante** de uma campanha da vila sobre uma leitura fechada. Ele libera
intervalos encerrados, aplica choques, liquida contratos válidos, apura mora, congela a leitura,
recolhe intenções e arbitra os pedidos que compartilham vagas ou saldo. Ele também mantém o
registro causal dos efeitos aplicados e os recibos idempotentes das operações, inclusive das
recusas.

Não entram nesta etapa a apresentação do navegador, as mecânicas econômicas que produzem
choques, contratos, direitos e obrigações, o avanço até uma data (TEM-05), a persistência dos
arquivos e a gravação no servidor (ARQ-01 e ARQ-02). O núcleo calcula só com inteiros validados
e não lê arquivos, relógio, rede ou modelo. A reversão de um instante estruturalmente inválido
devolve o diagnóstico e o estado anterior inteiro; nenhuma transação publica estado parcial.

**Sinal de bloqueio.** Saldo negativo ou referência causal a um efeito que ainda não existe na
leitura da fase. **Retomada.** Rejeitar o lote inteiro, localizar a operação, a linha e a causa
inicial, repetir o caso afetado com o estado anterior e anexar a evidência.

## 2. Valores, estado e fundação

Os ids de operação, efeito, conta, recurso e reserva, além do instante e dos contadores, são
inteiros seguros do perfil u32 (`TRANSACTION_INT_MAX = 4.294.967.295`), a mesma largura usada
pelos endereços de sorteio de TEM-02. Valores, capacidades, quantidades, prioridades e espera são
inteiros seguros; uma quantidade ou capacidade é positiva e um saldo nunca é negativo. O estado
fechado (`TransactionState`) guarda, em ordem canônica:

| Campo | Conteúdo |
| --- | --- |
| `instant` | Último instante fechado; um novo lote pode repetir o instante ou avançar, nunca voltar. |
| `drawKey` | Chave de campanha de 64 bits usada no sorteio nomeado de desempate. |
| `balances` | Contas donas de saldo não negativo, ordenadas por `account`; conta ausente vale zero. |
| `resources` | Recursos reserváveis com capacidade positiva, ordenados por `resource`. |
| `reservations` | Reservas ativas `[start, end)`, ordenadas por `reservation.id`; ids não reciclam. |
| `draws` | Livro de recibos de TEM-02, ordenado pelo endereço. |
| `receipts` | Recibos de operações aplicadas, recusadas, vencidas e em conflito, ordenados por operação e conteúdo. |
| `effects` | Registro causal ordenado pelo id crescente do efeito. |
| `nextReservation`, `nextEffect` | Próximos ids livres; só avançam. |

`createTransactionState` abre o estado a partir de uma fundação tipada: instante, chave de
sorteio, saldos e recursos. Ela recusa em `INVALID_FOUNDATION` id fora da largura, saldo negativo,
capacidade não positiva, chave inválida ou conta/recurso repetido. A fundação não grava nada em
arquivo. Os saldos de contas existentes permanecem mesmo quando chegam a zero; uma conta nova
nasce no primeiro crédito.

## 3. Operações, idempotência e recibos

Uma transação recebe três listas tipadas, opcionais: `shocks`, `contracts` e `intentions`. Cada
entrada tem um `operationId` estável e um `contentHash` calculado sobre o conteúdo canônico sem o
id (hash FNV-1a de 64 bits, não criptográfico, no formato de `hashState`). Os metadados da
intenção — direito, urgência, prazo e espera —, a causa declarada e as linhas na ordem dada fazem
parte do conteúdo.

| Situação | Resultado |
| --- | --- |
| Mesmo `operationId` e mesmo conteúdo já registrado | Devolve o recibo anterior em `replayed`, sem efeito, sorteio ou recibo novo. |
| Mesmo `operationId` e conteúdo diferente de um já registrado | Emite recibo `CONFLICT` com `OPERATION_CONFLICT` e o hash anterior, sem aplicar efeito. |
| Conteúdo idêntico repetido no mesmo lote | É deduplicado antes de qualquer fase ou sorteio e processado uma vez. |
| Dois conteúdos diferentes para um id novo no mesmo lote | Os dois viram recibos `CONFLICT`; nenhum é aplicado, em qualquer ordem de entrada. |
| Operação nova recusada por conflito esperado | Emite recibo `REFUSED` com o conflito e o motivo; não cria efeito. |
| Operação estruturalmente inválida | Aborta a transação com `INVALID_INPUT`; o estado anterior fica intacto. |

Reapresentar a mesma compra devolve o mesmo recibo. A recusa também é registrada e reapresentá-la
devolve a mesma recusa; para tentar de novo é preciso um `operationId` novo. O conflito de
conteúdo também é registrado uma vez e reapresentá-lo reproduz o mesmo recibo de conflito.
Recibos guardam `operationId`, `contentHash`, tipo, status (`APPLIED`, `REFUSED`, `OVERDUE`,
`CONFLICT`), instante, ids de efeitos e o conflito. A lista de recibos emitidos e a de repetidos
saem ordenadas; a de efeitos sai na ordem de criação e a de sorteios, na ordem canônica do
endereço.

## 4. Fases, leitura congelada e causas

As fases seguem a ordem de §3.4 do contrato. Cada fase lê a visão fechada da anterior; os efeitos
de uma fase ficam visíveis à seguinte. O redutor usa uma cópia privada do estado e só publica o
rascunho quando todas as fases terminam.

| Fase | Entrada | Efeito e recebido |
| --- | --- | --- |
| `CLOSE_INTERVALS` | Reservas ativas com `end <= instant` | Remove a reserva e grava `RELEASE` causado pelo efeito que a criou. |
| `APPLY_SHOCKS` | `shocks` | Aplica `BALANCE`; saldo negativo ou soma insegura aborta o lote. |
| `SETTLE_TRANSFERS` | `contracts` válidos e devidos | Liquida `BALANCE` de débito e crédito; quem não tem saldo fica para a fase seguinte. |
| `ASSESS_OVERDUE` | Contratos ainda não liquidados | Grava um fato `OVERDUE` com devedor, credor e valor; sem pagamento parcial. |
| `FREEZE_READINGS` | Estado fechado das fases anteriores | Nenhum efeito: fixa a leitura que decide elegibilidade, componentes e prioridade. |
| `COLLECT_INTENTS` | `intentions` | Valida direito, prazo e condições estáticas; recusa o resto com recibo. |
| `ARBITRATE` | Intenções elegíveis | Ordena componentes, sorteia empates nomeados e aplica cada pedido inteiro. |

A causa declarada por uma entrada (`cause`) precisa apontar para um efeito já presente na leitura
congelada da sua fase: efeitos de fases anteriores na mesma transação valem, efeitos que só serão
criados na arbitragem corrente não valem. Uma causa maior ou igual ao `nextEffect` dessa leitura
devolve `FUTURE_REFERENCE` e rejeita o lote inteiro. Dentro de uma operação, os efeitos formam uma
cadeia: o primeiro cita a causa declarada e cada efeito seguinte cita o efeito anterior da mesma
operação. Um contrato vencido cita a mesma causa declarada e um `RELEASE` cita o efeito que criou
a reserva.

## 5. Reservas, saldos, choques e contratos

O uso exclusivo é reservado em `[start, end)`: vale a partir de `start`, inclusive, e deixa de
valer no próprio segundo `end`. Uma intenção só pode reservar com `start >= instant` e
`end > start`; intervalo anterior ou vazio é `INVALID_INTERVAL`. Na fase de fechamento, a reserva
com `end <= instant` é liberada antes de qualquer nova reserva do mesmo instante.

Para um recurso com capacidade `C`, a soma das quantidades ativas em todo ponto coberto pelo
intervalo candidato precisa caber em `C`. A conferência olha o início do candidato e o início de
cada reserva existente que o sobrepõe; no primeiro ponto que transborda, o conflito informa a
quantidade pedida, a capacidade livre e a reserva de maior id ativa naquele ponto (a mais
recente) junto com a operação que a criou. `quantity > capacity` é
`SLOT_UNAVAILABLE` sem bloqueador. Nenhum recurso exclusivo recebe dois titulares novos no mesmo
intervalo de uma operação válida.

Saldos são inteiros não negativos. Uma transferência exige saldo suficiente na origem e soma
segura no destino; quem não tem saldo é recusado com `INSUFFICIENT_BALANCE` sem débito parcial.
Um choque é obrigatório: choque negativo que deixaria saldo negativo devolve `NEGATIVE_BALANCE`,
com `operationId`, conta, valor exigido e saldo disponível, e desfaz a transação inteira. Um
contrato válido e devido que não encontra saldo não derruba o lote: ele é apurado na fase de mora
e vira `OVERDUE`. Juros, pagamento parcial, renegociação e amortização pertencem às tarefas
econômicas que consumirão estes contratos.
O pagamento parcial e os livros de obrigações e recursos estão em
[livros da vila](<village-ledgers.md>) (LAR-04).

## 6. Componentes, prioridade e sorteio nomeado

Na coleta, ficam inelegíveis com recibo de recusa: direito zero (`NO_RIGHT`), prazo anterior ao
instante (`DEADLINE_PASSED`), linha de reserva com intervalo inválido, recurso desconhecido ou
quantidade acima da capacidade (`INVALID_INTERVAL`, `UNKNOWN_RESOURCE`, `SLOT_UNAVAILABLE`) e
transferência para a própria conta (`SELF_TRANSFER`). A falta de saldo e a disputa por vaga são
conferidas de novo na aplicação, contra o rascunho que já recebeu os pedidos anteriores.

As intenções elegíveis formam **componentes** ligados por recurso reservado ou por conta de
transferência (`from` ou `to`) compartilhada. Os componentes são processados pelo menor id de
operação (âncora), e os pedidos do componente obedecem a esta ordem total:

1. maior `right` (direito declarado; zero já foi filtrado);
2. maior `urgency`;
3. menor `deadline` (prazo mais cedo; `null` fica por último);
4. maior `waiting` (espera elegível contínua, em segundos inteiros, informada pelo chamador);
5. entre critérios exatamente iguais, permutação uniforme por sorteio `TIE_BREAK` de TEM-02.

O sorteio de um componente usa um único prefixo de endereço nomeado: domínio `TIE_BREAK`,
propósito `TRANSACTION_TIE_BREAK_PURPOSE = 1`, entidade = âncora do componente (menor
`operationId`), instante da transação, causa `TRANSACTION_TIE_BREAK_CAUSE = 0` e posição sucessiva
por escolha dentro do componente. Cada grupo empatado recebe uma permutação de Fisher-Yates
uniforme com sorteios uniformes sobre as posições restantes; a posição avança e o recibo entra no
livro `draws` e na saída `draws`. Um pedido sem empate não consome sorteio. Falha do sorteio
(`DRAW_CONFLICT`, rejeição esgotada ou endereço inválido) devolve `DRAW_ERROR` e desfaz o lote
inteiro, incluindo os sorteios do rascunho.

Cada pedido inteiro é aplicado em uma cópia privada; se uma linha posterior falhar (saldo que o
pedido anterior consumiu, vaga que outro titular tomou), a cópia é descartada, o recibo de recusa
é emitido e o próximo pedido tenta a sua vez. Assim uma falha não deixa reserva, saldo, efeito,
recibo aplicado ou sorteio parcial daquele pedido. O mesmo vale dentro do pedido: a reserva da
primeira linha não sobrevive à falha da transferência da última.

## 7. Registro causal

Cada efeito aplicado recebe o próximo `EffectId` e registra instante, fase, operação, linha,
causas, tipo e o valor afetado:

| Tipo | Campos específicos |
| --- | --- |
| `BALANCE` | conta e variação inteira com sinal. |
| `RESERVE` | recurso, titular, quantidade, início, fim e reserva criada. |
| `RELEASE` | a mesma reserva liberada. |
| `OVERDUE` | devedor, credor e valor não liquidado. |

Os ids de efeito só crescem e nunca são reciclados; todo `causes` referencia ids estritamente
menores, o que impede referência ao futuro por construção. O registro guarda o histórico mesmo
depois que a reserva deixa a lista ativa: o `RELEASE` aponta para o `RESERVE` que o originou.
O recibo de uma operação guarda os ids dos efeitos que ela produziu naquela transação; efeitos
automáticos posteriores (liberação) não reescrevem recibos já emitidos.

## 8. Erros estruturais e conflitos esperados

Erros (`TransactionError`) abortam a transação e devolvem o estado anterior:

| Código | Quando |
| --- | --- |
| `INVALID_INSTANT`, `PAST_INSTANT` | Instante fora da largura ou anterior ao último instante fechado. |
| `INVALID_INPUT` | Entrada fora da forma tipada, id inválido, linha vazia, quantidade/valor não positivo ou causa inválida. |
| `INVALID_FOUNDATION` | Fundação com saldo, capacidade, chave ou coleção inválida. |
| `FUTURE_REFERENCE` | Causa declarada ausente da leitura congelada da fase. |
| `NEGATIVE_BALANCE`, `AMOUNT_OVERFLOW` | Choque ou contrato deixaria saldo negativo ou soma insegura. |
| `EFFECT_EXHAUSTED`, `RESERVATION_EXHAUSTED` | Os contadores não comportam os efeitos ou reservas do lote. |
| `DRAW_ERROR` | O sorteio nomeado falhou. |

Conflitos esperados (`TransactionConflict`) recusam só a operação, emitem recibo e não derrubam
o lote: `OPERATION_CONFLICT`, `NO_RIGHT`, `DEADLINE_PASSED`, `INVALID_INTERVAL`,
`UNKNOWN_RESOURCE`, `SLOT_UNAVAILABLE`, `INSUFFICIENT_BALANCE`, `SELF_TRANSFER` e
`AMOUNT_OVERFLOW`. `SLOT_UNAVAILABLE` informa recurso, linha, quantidades e o bloqueador
(`blockingReservation`/`blockingOperation`) quando existe; `INSUFFICIENT_BALANCE` informa conta,
exigido e disponível. O conflito de operação informa o hash do conteúdo já registrado.

## 9. Ordem de entrada, limites e decisões locais

- O resultado não depende da ordem das listas de entrada: as entradas são ordenadas por
  `operationId` antes das fases, os componentes por âncora, os empates por critério e sorteio, e
  as coleções publicadas por id, hash ou endereço. A mesma operação repetida no lote é deduplicada.
- O perfil usa u32 para ids e instantes; os 50 anos de 365 dias (1.576.800.000 s) cabem nele.
  Valores e capacidades continuam inteiros seguros e são conferidos antes de qualquer soma.
- O hash de conteúdo é FNV-1a de 64 bits no serial canônico do motor; não é criptográfico e só
  identifica conteúdo, não serve de prova de segurança.
- A espera é um inteiro informado pela regra que propõe o pedido; o redutor não guarda uma fila
  de espera. O vencedor não altera o campo do perdedor. Acompanhar e zerar espera pertencem à
  regra de oferta e aos cenários de LAR-04/LAR-06.
- Contratos válidos são apresentados no instante devido, ordenados pelo `operationId`; a validade
  jurídica e o vencimento são decididos por quem produz a entrada. A mora é um fato `OVERDUE`; não
  há pagamento parcial, juro nem renegociação nesta etapa.
- Direito de uso é o campo `right` declarado pela intenção; um valor maior vence. Elegibilidade,
  acesso e capacidade são filtrados antes; direitos persistentes e mudanças de elegibilidade por
  choque ficam para as regras econômicas que consumirem o contrato.
- Dois conteúdos diferentes para um id novo no mesmo lote são ambos recusados; o redutor não
  escolhe um vencedor por ordem de chegada.
- A transação aceita pode repetir o último instante fechado (outra onda ou fase) e atualiza
  `state.instant`; nunca retrocede. O redutor não chama `runInstant`; a ligação com ondas e
  fases da agenda lógica pertence a TEM-05.

## 10. Casos de referência, testes e reprodução

Os testes de `packages/engine/src/village/transactions.test.ts` cobrem:

- duas reservas do último quarto de um recurso de capacidade quatro, com um só novo titular e a
  recusa nomeada do outro;
- reapresentar uma compra devolve o recibo, sem repetir efeito nem sorteio;
- o mesmo `operationId` com outro conteúdo vira recibo de conflito e não repete efeito;
- falha no último efeito do lote (choque que deixaria saldo negativo) devolve o diagnóstico e
  preserva o estado anterior, sem parcialidade;
- duas famílias disputando a mesma vaga com a compra de duas contrapartes falhando no último
  lançamento, em ordem de entrada invertida, produz o mesmo estado e nenhum efeito parcial;
- direito, urgência, prazo e espera decidem antes do sorteio nomeado, e o direito zero é recusado;
- `[start, end)` bloqueia até o segundo anterior ao fim e libera no início do segundo `end`;
- causa de uma fase anterior é aceita, e causa de um efeito futuro é `FUTURE_REFERENCE`;
- choque, contrato válido, contrato em mora e intenção do mesmo instante seguem a ordem das fases
  sem saldo negativo.

Cenários extras estão na seção TEM-04 do [backlog de testes](<test-backlog.md#tem-04--resolver-disputas-no-mesmo-instante>).
Comandos usados:

```text
npx vitest run --project engine src/village
npm run coverage
npm run lint
npm run typecheck
npm run docs:lint
```

## 11. Limites e reversão

**Limites.** O redutor não persiste estado nem grava arquivo; o formato durável e a leitura de
arquivos pertencem a ARQ-01/ARQ-02 e ao servidor. Ele não define as regras que produzem choques,
contratos, direitos, espera ou obrigações vencidas; recebe entradas tipadas e valida o que
consome. A cópia do rascunho por pedido é O(n) no tamanho das coleções e O(n²) no lote com muitos
pedidos; a medição de VIL-03 decide índices e cópias persistentes. Não há rota nova no servidor e
nenhum estado de sessão, preset ou calendário foi alterado.

**Reversão.** Retirar os módulos `transaction*.ts`, suas exportações e seus testes não altera
sessões, presets, campanhas ou formatos existentes, porque nenhum estado de transação foi
persistido nesta etapa. Se uma versão futura já tiver estados gravados, a reversão mantém o leitor
do formato e a última revisão íntegra; não há migração destrutiva.

## 12. Referências

- [Contrato observável da vila](<../architecture/village.md>), §3.4, §4.2, §7 e §8.
- [ADR 0033](<../architecture/adr/0033-village-and-world.md>),
  [ADR 0034](<../architecture/adr/0034-village-civil-time-and-identities.md>),
  [ADR 0035](<../architecture/adr/0035-village-addressed-draws.md>),
  [ADR 0036](<../architecture/adr/0036-village-schedule.md>) e
  [ADR 0037](<../architecture/adr/0037-village-transactions.md>).
- [Agenda lógica](<village-schedule.md>), [sorteios endereçados](<village-draws.md>) e
  [tempo civil](<village-time.md>).
- [Pesquisa, R01, R04 e R10](<../studies/AI-Fantasy-Pesquisa.md>) e
  [síntese da pesquisa](<../planning/research-findings.md>).
- [Testes e cenários](<test-backlog.md>) e
  [avaliação das transações](<../evaluation/2026-12-19-tem-04-village-transactions.md>).
