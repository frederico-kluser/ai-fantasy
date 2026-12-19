# ADR 0037 — Resolver transações da vila de forma atômica e idempotente

- **Status:** Proposto
- **Data:** 2026-12-19
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0033](<0033-village-and-world.md>),
  [ADR 0034](<0034-village-civil-time-and-identities.md>),
  [ADR 0035](<0035-village-addressed-draws.md>),
  [ADR 0036](<0036-village-schedule.md>), TEM-04, D-36 a D-43,
  [contrato da vila](<../village.md>) §3.4 e §4.2,
  [transações da vila](<../../engineering/village-transactions.md>)

## Contexto

Um mesmo instante da vila reúne liberações de reservas, choques, contratos válidos, mora e
intenções de vários moradores que disputam as mesmas vagas ou o mesmo saldo. A ordem de leitura,
de trabalhadores e de inserção não pode decidir o vencedor; um efeito de uma ação precisa ficar
visível só na fase seguinte; e uma falha no meio de uma compra não pode deixar metade da reserva,
do saldo, de um fato ou de um sorteio publicada.

O contrato da vila exige idempotência por operação e conteúdo, recibo também para recusas,
arbitragem por direito, urgência, prazo, espera e sorteio nomeado entre iguais e reservas no
intervalo fechado no início e aberto no fim. TEM-01 fixou tempo e identidade, TEM-02 o sorteio
endereçado e TEM-03 a agenda e as ondas. Faltava um redutor puro que aplicasse essas regras em
uma transação privada e publicasse o estado fechado só no sucesso. As mecânicas econômicas que
produzem choques, contratos e direitos continuam fora desta etapa.

## Decisão

1. **Redutor puro e transação privada.** `runTransaction` recebe o estado fechado e as entradas
   tipadas de um instante (`shocks`, `contracts`, `intentions`), ordena-as por operação e percorre
   as fases `CLOSE_INTERVALS`, `APPLY_SHOCKS`, `SETTLE_TRANSFERS`, `ASSESS_OVERDUE`,
   `FREEZE_READINGS`, `COLLECT_INTENTS` e `ARBITRATE`. Todas as fases usam uma cópia do estado. Um
   erro estrutural devolve o diagnóstico e o estado anterior; uma recusa esperada emite recibo
   parcial da operação e não derruba o lote.
2. **Identidade idempotente e conteúdo.** Cada entrada tem `operationId` (u32) e um
   `contentHash` FNV-1a de 64 bits do conteúdo canônico sem o id. Mesmo id e mesmo conteúdo
   devolvem o recibo anterior; conteúdo diferente com o mesmo id emite `CONFLICT` com o hash
   anterior e não aplica efeito. A recusa também ganha recibo e é reapresentada como recusa.
   Conteúdos idênticos no lote são deduplicados; dois conteúdos diferentes para um id novo no
   mesmo lote são ambos recusados em conflito, sem escolha por ordem de chegada.
3. **Intervalos e recursos.** Reservas usam `[start, end)` com `start >= instant` e
   `end > start`. No fechamento do instante, reservas com `end <= instant` são liberadas e viram
   um efeito `RELEASE` causado pelo efeito que as criou. A capacidade de um recurso é conferida
   em todos os pontos de mudança do intervalo; um recurso exclusivo tem um só ocupante por
   instante e um pedido acima da capacidade é recusado. Saldos são inteiros não negativos; uma
   conta ausente vale zero. A soma é conferida contra o inteiro seguro antes de qualquer crédito.
4. **Choques, contratos e mora.** Choques são obrigatórios: um choque que deixaria saldo negativo
   devolve `NEGATIVE_BALANCE` e desfaz o lote. Contratos válidos e devidos são liquidados na fase
   de transferências; os que não encontram saldo são apurados na fase de mora como um fato
   `OVERDUE`. A liquidação termina antes da apuração, então um recebimento do mesmo instante pode
   pagar o contrato vencido nele, como no exemplo de §9.1 do contrato. Pagamento parcial, juros,
   renegociação e demais mecânicas econômicas ficam fora.
5. **Componentes e arbitragem.** Intenções com direito, prazo e linhas elegíveis formam
   componentes ligados por recurso reservado ou conta de transferência compartilhada. A ordem
   entre pedidos é `right` (maior vence), `urgency` (maior), `deadline` (menor; nulo por último) e
   `waiting` (maior); empates exatos recebem uma permutação uniforme por sorteio `TIE_BREAK` de
   TEM-02, com endereço nomeado por âncora do componente (menor `operationId`), instante, causa
   zero, propósito um e posição sucessiva. Componentes processam-se por âncora. Cada pedido inteiro
   é aplicado em cópia privada e revalidado contra o rascunho; se uma linha falhar, o pedido inteiro
   é recusado sem efeito parcial. O mesmo vale quando a primeira linha consome vaga ou saldo que a
   segunda linha precisava.
6. **Registro causal.** Todo efeito aplicado recebe o próximo id sequencial, a fase, a operação,
   a linha e as causas anteriores. O primeiro efeito de uma operação cita a causa declarada (que
   precisa existir na leitura congelada da fase), os seguintes citam o efeito anterior; um
   contrato vencido e um `RELEASE` seguem a mesma regra. Causa ausente da leitura é
   `FUTURE_REFERENCE` e rejeita o lote. Os ids nunca são reciclados e toda causa é estritamente
   menor que o efeito.
7. **Perfil e fronteira.** Ids e instantes usam u32, a mesma largura dos sorteios de TEM-02; os
   50 anos da campanha cabem nela. O redutor é puro, não persiste, não lê arquivos e não chama a
   agenda; a persistência e a gravação pertencem a ARQ-01/ARQ-02 e ao servidor, e a ligação com
   ondas e fases da agenda lógica pertence a TEM-05.

## Consequências

### Positivas

- Duas reservas do último quarto terminam com um único novo titular; a outra recebe recibo de
  recusa com recurso, quantidade e bloqueador, e a inversão da entrada não muda o resultado.
- Reenviar uma compra não repete efeito, dinheiro, reserva nem sorteio; o mesmo id com outro
  conteúdo vira conflito registrado, sem sobrescrever o recibo original.
- Uma falha no último efeito de um lote ou de uma operação com duas contrapartes preserva o estado
  anterior e informa a operação, a linha, a conta e os valores do conflito.
- A leitura congelada e a ordem explícita de fases mantêm determinismo mesmo com entradas em
  ordem arbitrária, e cada efeito pode ser seguido até suas causas.
- O resultado é reproduzível sem rede, chave, relógio ou modelo; os testes usam só dados
  sintéticos.

### Negativas / custos

- O rascunho copia coleções a cada pedido e a conferência de capacidade percorre reservas a cada
  linha; lotes grandes podem pedir um índice ou cópia persistente em VIL-03.
- O hash de conteúdo é de 64 bits e não criptográfico; ele identifica conteúdo para replay, não
  prova autoria nem segurança.
- A espera é um inteiro fornecido pela regra que propõe o pedido; o redutor não mantém fila de
  espera nem zera o campo do perdedor automaticamente.
- Contratos válidos e devidos entram já qualificados; regras de validade, juros e pagamento
  parcial precisam de tarefas econômicas próprias.

### Riscos

- Um estado carregado de fora sem validação de esquema pode ter ids de efeito com lacunas; a
  checagem de causa supõe o registro denso produzido por `createTransactionState` e
  `runTransaction`. ARQ-01/ARQ-02 devem validar o estado antes de reabri-lo.
- O sorteio de desempate é consumido para todo grupo de critérios exatamente iguais dentro de um
  componente, mesmo quando as reservas seriam compatíveis sem disputa; isso é determinístico, mas
  aumenta o livro de sorteios.
- A ligação com a agenda de TEM-03 ainda não existe; um perfil que execute o mesmo instante em
  ondas diferentes precisa chamar o redutor na fase declarada e preservar o estado entre ondas.

## Alternativas consideradas

- **Aplicar linha a linha no estado real e tentar desfazer no erro.** Simples no caminho feliz,
  mas arrisca publicar saldo, reserva, efeito ou sorteio parcial se uma linha posterior falhar.
  A cópia privada e a recusa do pedido inteiro evitam isso.
- **Idempotência só pelo id ou só pelo conteúdo.** O id sozinho aceitaria conteúdo trocado sem
  conflito; o conteúdo sozinho duplicaria a mesma operação com id diferente. A combinação dos dois
  fixa os dois casos.
- **Fila global de prioridade ou sorteio global por instante.** Facilitaria a implementação, mas
  acoplaria pedidos sem recurso ou saldo comum e faria o resultado depender de um componente
  distante. Componentes ligados por recurso ou conta preservam a independência.
- **Desempate por menor id ou por ordem de entrada.** Barato, porém injusto e dependente da ordem
  de inserção; o sorteio nomeado de TEM-02 dá permutação uniforme e reproduzível.
- **Registrar a gravação no servidor nesta etapa.** Exigiria escolher formato e transação de
  arquivo antes de ARQ-01; o redutor puro entrega o estado e os recibos que essas tarefas
  persistirão.

## Critérios de verificação

- `packages/engine/src/village/transactions.test.ts` cobre reservas do último quarto, compra
  reapresentada, conflito de conteúdo, falha no último efeito, inversão de duas famílias com compra
  de duas contrapartes falhando no último lançamento, critérios de prioridade, intervalo
  `[start, end)`, causa de fase anterior, referência futura e ordem choque → contrato → mora →
  intenção.
- A API pública está em `@ai-fantasy/engine` (`runTransaction`, `createTransactionState`, os ids,
  os tipos de estado, recibo, efeito, conflito e erro) e a lista exaustiva de
  `packages/engine/src/index.test.ts` inclui os nomes novos.
- Nenhum teste usa rede, chave, relógio ou modelo; nenhum número quebrado ou aleatoriedade fora do
  livro de sorteios entra no estado.
- A especificação em [transações da vila](<../../engineering/village-transactions.md>) registra as
  decisões locais, os limites e a evidência em
  [avaliação](<../../evaluation/2026-12-19-tem-04-village-transactions.md>).

## Reversão

Retirar os módulos `transaction*.ts`, suas exportações, os testes e o suporte de teste não altera
sessões, presets, calendários ou campanhas existentes, porque nenhum estado de transação foi
persistido nesta etapa. Se uma versão futura já tiver estados gravados, a reversão mantém o
leitor do formato e a última revisão íntegra; não há migração destrutiva.
