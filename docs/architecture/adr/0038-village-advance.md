# ADR 0038 — Avançar a vila por saltos até um instante alvo

- **Status:** Proposto
- **Data:** 2026-12-19
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0033](<0033-village-and-world.md>),
  [ADR 0034](<0034-village-civil-time-and-identities.md>),
  [ADR 0035](<0035-village-addressed-draws.md>),
  [ADR 0036](<0036-village-schedule.md>),
  [ADR 0037](<0037-village-transactions.md>), TEM-05, BASE-03, R04 e R09,
  [contrato da vila](<../village.md>) §3.4, §4.2 e §8,
  [avanço da vila](<../../engineering/village-advance.md>)

## Contexto

TEM-03 fixou a fila lógica de um instante e as cascatas; TEM-04 fixou o redutor transacional
de um instante, os recibos idempotentes, a arbitragem e o registro causal. Faltava executar
um estado fechado até uma data sem varrer segundos vazios, acordando nos eventos da agenda e
nos limiares de contadores passivos, e provar que o salto tem a mesma história que uma
referência de passos curtos.

O contrato da vila exige que uma pausa do operador só se publique entre instantes fechados,
que um evento posterior ao limite continue pendente, que execução contínua e particionada
tenham o mesmo histórico, restos, agenda e próxima chave. O estudo R04 pede restos por
unidade de tempo, o acumulador `z = d × x + a` avançado antes de dividir, o primeiro limiar
pertinente, alarmes que invalidam saltos e passos locais quando o arredondamento a cada passo
altera o desfecho. R09 pede que restos e limites não sejam arredondados para pontos-base em
cada avanço. As mecânicas econômicas e os perfis de longo prazo continuam em outras tarefas.

## Decisão

1. **Estado fechado e API pura.** `VillageAdvanceState` reúne o instante fechado, a transação
   fechada nele, a agenda lógica, os contadores passivos e a pausa do operador.
   `advanceVillage(state, target, rule, options?)` recebe o estado fechado, o alvo e uma
   regra pura de evento, e devolve `advance`, diagnóstico, histórico e `nextWake`. O intervalo
   é `(a, b]`: eventos e limiares em `b` fecham nele e nenhum evento posterior a `b` é
   consumido. `createVillageAdvanceState` valida e canoniza a fundação; `setOperatorPause`
   publica a pausa entre instantes fechados.
2. **Contadores passivos com resto.** Cada contador guarda `level` e `remainder` de
   `z = scale × level + remainder`, com taxa inteira por unidade de tempo. O avanço calcula o
   novo `z`, satura no piso e no teto e só então divide com piso e resto. Todos os produtos e
   somas são conferidos contra o inteiro seguro. Limiar `RISE` cruza quando o nível vem de
   baixo e alcança o nível; `FALL` cruza espelhado pelo limite `d × (h + 1) − 1`. O lado do
   nível antes e depois do trecho é o latch: o cruzamento é consumido uma vez e volta a armar
   quando o contador retorna ao outro lado.
3. **Primeiro limiar e saltos demonstráveis.** O próximo despertar é o menor entre a primeira
   entrada da agenda e o primeiro limiar pertinente. O laço integra os contadores até o
   despertar, processa os eventos devidos com `runInstant` e uma regra pura que devolve ações
   de agenda, choques, contratos, intenções e trocas de contador, aplica as transações no
   instante fechado e registra o histórico. Nada é saltado: evento, limiar e troca de taxa
   interrompem o salto. Para taxa constante, a composição de `z` prova que dividir o intervalo
   preserva nível, resto e cruzamentos.
4. **Ligação com agenda e transações.** A agenda resolve ondas e fases pela chave de TEM-03;
   o redutor resolve as fases internas de TEM-04. Depois de completar o lote de agenda de um
   instante, o avanço chama `runTransaction` uma vez com todas as entradas tipadas coletadas
   das decisões. Um despertar só de limiar ou a projeção até o alvo sem evento chama a
   transação vazia no instante fechado, que também fecha intervalos e libera reservas devidas.
   Regras do mesmo instante leem a mesma visão congelada; para reagir a um efeito, agendam o
   próximo evento. As substituições de contador entram depois do processamento do evento e
   são validadas como qualquer outro contador.
5. **Resultados separados e falha sem parcialidade.** `REACHED` é o término do intervalo;
   `IDLE` é a ausência de próximo evento ou limiar; `THRESHOLD` é o limiar anterior ao alvo
   que o chamador precisa tratar; `PAUSED` é a pausa do operador. Falha é um `Result` com
   `SCHEDULE_ERROR`, `TRANSACTION_ERROR`, `COUNTER_OVERFLOW`, `INVALID_STATE`,
   `INVALID_COUNTER` ou `INVALID_INSTANT`. Agenda, transação e contador são copiados em
   rascunho privado: uma falha devolve o diagnóstico e o chamador mantém o estado anterior
   inteiro, sem evento, efeito, recibo, sorteio ou resto consumido.
6. **Histórico, próxima chave e referência.** Cada instante com causa gera um registro com
   entradas processadas, recibos, efeitos, sorteios e cruzamentos; instantes sem causa não
   produzem registro. O estado fechado conserva a transação, a agenda, os contadores com
   restos e a pausa; `nextWake` informa o próximo despertar. Execução contínua e particionada
   produzem o mesmo estado, histórico, hash canônico, restos, agenda e próxima chave. A
   comparação de um mês em `scripts/eval/village-advance.ts` confronta o salto com uma
   referência independente de passos de 1 s e com partições diárias e nos cortes
   7/43.200/86.399/86.400.
7. **Fronteira e perfil.** O avanço é puro e usa inteiros validados; não persiste, não lê
   arquivo, relógio, rede ou modelo e não grava no servidor. A persistência pertence a
   ARQ-01/ARQ-02, as mecânicas econômicas às tarefas de economia e o orçamento de operações
   a VIL-03. Instantes e ids seguem o perfil u32 de TEM-02/TEM-04; os 50 anos de 365 dias
   cabem nele.

## Consequências

### Positivas

- Um dia, um mês ou um ano vazio avançam por salto sem varrer segundos vazios; o primeiro
  evento ou limiar interrompe o salto e o estado sai fechado no limite.
- O resto por unidade de tempo elimina o erro de descartar frações a cada passo: três passos
  de 1 s preservam 7498 até o terceiro segundo e o salto de 3 s alcança 7500.
- Avanço integral e dividido coincidem em estado, histórico, restos, agenda e próxima chave;
  um evento futuro continua pendente e um evento no limite é consumido uma única vez.
- Pausa, término, vazio, limiar e falha têm resultados e erros distintos, e nenhuma falha
  publica parcialidade.
- O motor continua determinístico e reproduzível sem rede, chave, relógio ou modelo, com uma
  referência de passos curtos reproduzível para a evidência.

### Negativas / custos

- O avanço chama o redutor uma vez por instante fechado, mesmo quando um despertar é só de
  limiar; isso é barato para o perfil atual, mas aumenta a contagem de transações e precisa
  ser medido em VIL-03.
- Regras do mesmo instante não leem efeitos de transação umas das outras; perfis que
  precisem dessa visibilidade agendam outro evento, com uma onda ou um segundo a mais.
- Uma troca direta de nível por regra não dispara limiar por si só; o perfil precisa agendar
  o evento ou tratar o limiar na própria regra.
- O histórico registra só instantes com causa; consumidores que precisem de uma trilha por
  segundo devem reconstruir a projeção a partir do estado.

### Riscos

- O contador e o redutor usam larguras diferentes (inteiros seguros para níveis e u32 para
  instantes e ids); um produto fora do inteiro seguro devolve `COUNTER_OVERFLOW` em vez de
  saturar silenciosamente. Perfis muito longos precisam escolher escalas e taxas que caibam.
- O avanço não tem orçamento de operações por chamada; um alvo com muitos eventos pode
  executar trabalho proporcional ao número de eventos até o limite de VIL-03.
- Sem persistência nesta etapa, retomar uma campanha real ainda depende de ARQ-01/ARQ-02; o
  contrato já exige que o estado fechado contenha agenda, restos e próxima chave.

## Alternativas consideradas

- **Varrer cada segundo e aplicar as regras em todos os passos.** Simples de comparar, mas
  proibido pelo objetivo de não varrer segundos vazios e caro para 50 anos; fica só como
  referência de teste.
- **Descartar o resto a cada passo.** Seria mais simples, mas três passos de 1 s ficariam em
  7498 em vez de 7500 e a composição de intervalos deixaria de valer.
- **Saltar direto para o próximo evento, sem limiares.** Perderia o primeiro cruzamento de
  urgência ou necessidade e deixaria o perfil decidir com um estado já ultrapassado.
- **Chamar uma regra para o cruzamento de limiar dentro do avanço.** Acoplaria o avanço a uma
  política de decisão que ainda não existe e esconderia do chamador a escolha de trocar taxa,
  agendar evento ou registrar fato; `THRESHOLD` devolve o estado fechado e deixa a decisão
  explícita.
- **Guardar um latch por limiar no estado.** O lado do nível antes e depois do trecho já
  determina se o cruzamento é novo; o latch extra seria redundante e mais um campo a validar.
- **Várias chamadas ao redutor por fase da agenda.** Mais fiel à letra do pseudocódigo, mas
  exigiria decidir visibilidade de efeitos entre fases da agenda e multiplicaria transações;
  uma chamada por instante fechado depois do lote de agenda preserva as fases internas de
  TEM-04 e é suficiente para as regras desta etapa.

## Critérios de verificação

- `packages/engine/src/village/advance.test.ts` cobre o dia em quatro avanços, o ano vazio,
  a interrupção no meio de eventos simultâneos, os cortes 7/43.200/86.399/86.400 com cobrança
  no limite e transferência futura, a pausa do operador, os limiares de subida e descida, o
  resto e a composição do intervalo, a troca local de taxa e o alvo anterior.
- `scripts/eval/village-advance.test.ts` e `node scripts/eval/village-advance.ts` mostram a
  paridade do mês contínuo, particionado e de passos de 1 s em estado, histórico, restos,
  agenda, próxima chave e hash canônico.
- A API pública está em `@ai-fantasy/engine` (`advanceVillage`, `createVillageAdvanceState`,
  `createPassiveCounter`, `setOperatorPause` e os tipos) e a lista exaustiva de
  `packages/engine/src/index.test.ts` inclui os nomes novos.
- Nenhum teste usa rede, chave, relógio real ou modelo; o motor não usa `any`, números
  quebrados, `Date` ou aleatoriedade fora do livro de sorteios.
- A especificação em [avanço da vila](<../../engineering/village-advance.md>) registra as
  decisões locais, os limites e a evidência em
  [avaliação](<../../evaluation/2026-12-19-tem-05-village-advance.md>).

## Reversão

Retirar os módulos `advance*.ts`, suas exportações, os testes, o script de comparação e a
documentação não altera sessões, presets, calendários ou campanhas existentes, porque nenhum
estado de avanço foi persistido nesta etapa. Se uma versão futura já tiver estados gravados,
a reversão mantém o leitor do formato e a última revisão íntegra; não há migração destrutiva.
