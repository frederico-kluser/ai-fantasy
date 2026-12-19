# ADR 0043 — Escriturar recursos e obrigações financeiras da vila

- **Status:** Proposto
- **Data:** 2026-12-19
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0033](<0033-village-and-world.md>),
  [ADR 0034](<0034-village-civil-time-and-identities.md>),
  [ADR 0037](<0037-village-transactions.md>),
  [ADR 0040](<0040-village-foundation-and-households.md>), LAR-01, LAR-04, R10,
  [contrato da vila](<../village.md>) §3.4, §4.2 e §8,
  [livros da vila](<../../engineering/village-ledgers.md>)

## Contexto

A vila já tem tempo civil, identidades, sorteios, agenda, transações atômicas,
avanço, arquivo e a fundação de duas famílias. Falta a história auditável do que
cada morador ou família possui, deve e deve receber: estoques, moeda,
reservas de disponibilidade e obrigações financeiras. R10 mostra que conservar
o total de moeda não basta: com caixas de 150 e zero e dívida de 130, um
pagamento de 60 deixa 90, 60 e dívida 70, mas reaplicar o mesmo pagamento
deixaria 30, 120 e dívida 10. Os dois cenários conservam 150 de moeda; a
idempotência depende da identidade da operação, da contrapartida e do saldo da
obrigação.

A fundação de LAR-01 separou presença, residência, propriedade e acesso, mas
não declarou contas, estoques nem obrigações. TEM-04 já definiu o perfil de
operação u32, o hash de conteúdo e os recibos de conflito e recusa, e TEM-01
fixou o vencimento contratual preso ao calendário da contratação. O mercado
completo e a sucessão patrimonial são tarefas posteriores, então esta decisão
precisa fixar o recorte doméstico e a fronteira sem antecipar preços, herança
ou lei de inadimplência.

## Decisão

1. **Livro canônico e puro.** `VillageLedger` (`LEDGER_FORMAT_VERSION = 1`)
   guarda contas, recursos, saldos, reservas, obrigações, lançamentos, recibos
   e contadores ordenados. `createVillageLedger` abre o livro a partir da
   fundação de LAR-01 e de um documento `VillageLedgerFoundation` validado por
   esquema estrito. O estado usa só ids, enums, inteiros e instantes; não lê
   relógio, arquivo, rede, sorteio ou modelo.
2. **Unidades inteiras e contas com titular.** Cada recurso tem um `ResourceId`
   e uma espécie fechada: `CURRENCY` (moeda de conta) ou `GOODS` (estoque
   físico). Toda quantidade é inteira e positiva; saldos são não negativos e
   par ausente vale zero. Uma conta pertence a um morador ou a uma família
   (`LedgerHolder`), e mais de uma conta pode pertencer ao mesmo titular. As
   consultas `holderBalances` e `accountLedger` leem saldo, reserva e saldo
   livre por pessoa, família ou conta.
3. **Lançamentos com origem e destino.** Toda movimentação é um lançamento de
   partidas dobradas com origem, destino, recurso, valor e operação. `OPENING`
   vem de `FOUNDATION`; `PRODUCTION` vem de `PRODUCTION`; `LOSS` vai para
   `LOSS`; `TRANSFER`, `LOAN` e `PAYMENT` vão de uma conta a outra. Não existe
   operação que crie recurso sem origem nem débito sem contrapartida. O relatório
   `resourceLedger` devolve, por recurso, contas, origens, destinos e o
   fechamento `total = fontes externas − destinos externos`.
4. **Reservas e liquidação parcial.** Uma reserva bloqueia quantidade de uma
   conta e de um recurso sem mover saldo: `0 ≤ R ≤ X`, livre `= X − R`. Perda,
   transferência, empréstimo e pagamento conferem o saldo livre; uma perda de
   quantidade reservada é recusada com `INSUFFICIENT_FREE` até uma liberação ou
   redução explícita. O pagamento de uma obrigação pode ser parcial, reduzindo
   `outstanding` e movendo exatamente a mesma quantia entre devedor e credor.
   Sobrepagamento e obrigação quitada são recusados sem efeito.
5. **Primeiro empréstimo com vencimento de TEM-01.** O empréstimo é uma ordem
   `LOAN` que transfere moeda existente da conta do credor para a do devedor,
   cria a obrigação com `principal = outstanding` e registra o lançamento
   `LOAN`. O fato de criação identifica a obrigação e o vencimento; o valor
   resolve a data civil pelo calendário vigente com `contractDeadline` de
   TEM-01 e guarda o `Deadline` resolvido. Reforma posterior do calendário não
   move o vencimento. Não há criação de moeda por empréstimo, juros, mora nem
   renegociação nesta etapa.
6. **Livros por obrigação e por conta com chaves de operação.** Cada ordem
   tem `operationId` u32 e recibos com `contentHash` FNV-1a de 64 bits sobre os
   campos canônicos. O mesmo id com o mesmo conteúdo devolve o recibo anterior
   sem repetir efeito; conteúdo diferente com o mesmo id gera `CONFLICT` com
   `OPERATION_CONFLICT`; a recusa também gera recibo e é reaplicável. Ordens
   novas de um lote são aplicadas em ordem crescente de `operationId`, sem
   depender da ordem da lista. Lançamentos e recibos guardam a operação, a
   obrigação e a reserva; `accountLedger` e `obligationLedger` expõem os dois
   livros. Ordem malformada ou contador esgotado aborta o lote com o estado
   anterior intacto.
7. **Fechamento e validação.** `checkVillageLedger` confere a ordem canônica,
   as referências, as reservas dentro do saldo, o vencimento de cada obrigação
   contra o calendário, a reprodução de cada saldo pelos lançamentos e o
   fechamento de cada obrigação (`principal − pagamentos = outstanding`).
   `villageLedgerFoundationSchema`, `villageLedgerSchema`,
   `parseVillageLedgerFoundation` e `parseVillageLedger` são o portão para
   dados externos; versão desconhecida é recusa tipada.
8. **Fronteira doméstica e reuso.** Mercado completo, preços, lances, câmbio,
   consumo como destino próprio, produção com insumos, impostos, salários,
   juros, mora, renegociação, perdão, herança e sucessão ficam fora. O caso
   reproduzível fica em `eval/village/ledgers` e usa as duas famílias de
   LAR-01. O perfil u32, o hash de conteúdo, os recibos de conflito/recusa e a
   noção de operação vêm de TEM-04; o redutor de transações não é embutido
   como estado porque trabalha com um saldo por conta e reservas por
   capacidade. Ele arbitra propostas concorrentes antes do livro, e o livro
   recebe as ordens vencedoras com suas chaves.

## Consequências

### Positivas

- O mesmo pagamento reaplicado devolve o mesmo recibo, preserva caixas e
  obrigação e deixa a dívida em 70 em vez de cair para 10; o total de moeda
  deixa de ser a única prova.
- Toda unidade tem origem e todo débito tem contrapartida; o relatório por
  recurso e fonte distingue fundação, produção, perda, transferência,
  empréstimo e pagamento.
- Reservas de alimento impedem que uma perda destrua quantidade já
  comprometida sem decisão explícita, e a liquidação parcial é um único débito
  e crédito ligados à obrigação.
- O vencimento do primeiro empréstimo é reproduzível e imune a reforma de
  calendário; a dívida e o direito são lidos do mesmo saldo em aberto e não
  divergem por construção.
- Tudo é reproduzível sem rede, chave, relógio ou modelo, com dados sintéticos
  e consultas diretas por pessoa, família, conta ou obrigação.

### Negativas / custos

- O livro tem seu próprio estado e não substitui `TransactionState`; a
  integração com arbitragem de mercado exigirá uma conversão explícita das
  propostas vencedoras em ordens do livro.
- A ordenação por `operationId` não é um sorteio justo entre pagamentos
  simultâneos; quem propõe ordens precisa decidir prioridades e empates antes
  do livro.
- A validação semântica percorre saldos, lançamentos e recibos e é linear no
  tamanho do livro; campanhas longas podem pedir índices ou medição própria.
- A reserva de estoque não tem prazo nem redução automática; cancelar ou
  reduzir exige um `RELEASE` explícito, o que adiciona uma ordem em troca de
  auditoria.

### Riscos

- Se uma tarefa futura alterar um saldo sem lançamento ou ligar pagamento a
  outra conta que não o devedor, o fechamento e a imputação quebram; a
  conferência semântica deve continuar no caminho de restauração.
- Multimoeda sem câmbio pode tentar comparar recursos diferentes; cada
  relatório e obrigação é por recurso, e converter moedas exige tarefa própria.
- Sem um elo explícito com ARQ-02/ARQ-03, um estado de livro restaurado sem
  `parseVillageLedger` poderia trazer recibo ou lançamento órfão; a persistência
  deve passar pelo esquema e pela conferência.

## Alternativas consideradas

- **Guardar só o total de moeda e o saldo por conta.** Simples, mas não
  distingue uma obrigação de 70 de uma segunda baixa de 60; rejeitada pelo
  controle de R10 e pelo sinal de bloqueio de débito duplicado.
- **Embutir `runTransaction` como estado do livro.** Reaproveitaria fases e
  arbitragem, mas `TransactionState` tem um saldo por conta, recursos de
  capacidade e contratos sem liquidação parcial; adaptá-lo ao livro misturaria
  duas identidades de saldo e dois livros de recibos. A composição por ordens
  mantém cada contrato no seu lugar.
- **Usar o próprio `operationId` como hash de conteúdo.** O id sozinho
  aceitaria conteúdo trocado na mesma chave; o par id e hash distingue reenvio
  legítimo de conflito, como em TEM-04.
- **Reserva com cancelamento implícito na perda.** Evitaria uma ordem, mas
  apagaria quem era dono da reserva e deixaria a perda decidir sozinha o que
  estava comprometido; rejeitada em favor da recusa com reserva preservada.
- **Empréstimo que cria moeda.** Ampliaria o sistema sem banco nem passivo do
  emissor; LAR-04 usa empréstimo de caixa existente, como pede R10.

## Critérios de verificação

- `packages/engine/src/village/ledger.test.ts` cobre o empréstimo de 130 com
  vencimento de TEM-01, o pagamento de 60 com caixas 90/60 e dívida/direito 70,
  o reenvio do mesmo recibo, o conflito da mesma chave com valor 50, os dois
  pagamentos simultâneos de 70, a perda de alimento reservado, a produção e a
  perda com fechamento por fonte, as consultas por família e a ida e volta por
  JSON.
- `scripts/eval/village-ledgers.test.ts` repete o caso reproduzível de
  `eval/village/ledgers`, incluindo 1.296.000 de vencimento, `INSUFFICIENT_FREE`
  com 6 livres e 4 reservados, e `OBLIGATION_SETTLED` na segunda ordem final.
- A API pública em `@ai-fantasy/engine` inclui as operações e os tipos do
  livro, e a lista exaustiva de `packages/engine/src/index.test.ts` contém os
  nomes novos.
- Nenhum teste usa rede, chave, relógio real ou modelo; números quebrados,
  aleatoriedade e ordem implícita ficam fora do estado.
- `npm run lint`, `npm run typecheck`, `npm run docs:lint` e os testes do motor
  e dos cenários passam; a evidência está em
  [verificação dos livros](<../../evaluation/2026-12-19-lar-04-village-ledgers.md>).

## Reversão

Retirar os módulos `ledger*.ts`, suas exportações, os testes, o caso em
`eval/village/ledgers` e a documentação não altera fundações, sessões ou
campanhas existentes, porque nenhum estado de livro foi persistido nesta
etapa. Se uma versão futura já tiver livros gravados, a reversão mantém o
leitor do formato e a última revisão íntegra; versão desconhecida é recusa
tipada, nunca leitura permissiva.
