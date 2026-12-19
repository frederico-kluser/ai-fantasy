# Tempo civil e identidade estável da vila

> **TEM-01 · 2026-12-19.** Fixa a implementação do tempo civil e das identidades persistentes da
> vila. O contrato observável está no [contrato da vila](<../architecture/village.md>) (§3.2 e
> §3.4); a decisão estrutural está no
> [ADR 0034](<../architecture/adr/0034-village-civil-time-and-identities.md>). O módulo fica em
> `packages/engine/src/village/` e é exportado por `@ai-fantasy/engine`. Nenhuma rota ou arquivo
> de gravação do servidor foi alterado nesta etapa.

## 1. Instante, época e horizonte

- `Instant` é um inteiro seguro de segundos desde a época imutável da campanha. `toInstant`
  recusa qualquer outro valor com `INVALID_INSTANT`; `-0` vira `0`.
- Um dia civil tem `SECONDS_PER_DAY` = 86.400 segundos, sem segundo intercalar. O dia de um
  instante é `floorDiv(instant, SECONDS_PER_DAY)`.
- O primeiro horizonte de referência tem `HORIZON_YEARS` = 50, `HORIZON_DAYS` = 18.250 e
  `HORIZON_SECONDS` = 1.576.800.000. Esses números descrevem 50 anos de 365 dias; o calendário
  declarado pela fundação define as datas.
- `CampaignEpoch` liga o instante zero à data civil e à versão do calendário que a declara.
  O instante zero é o início do dia dessa data.

## 2. Calendário versionado

`CalendarSet` reúne a época e uma lista ordenada de `CalendarVersion`. Cada versão tem id,
`validFrom` (início de vigência, alinhado a um dia), `anchor` (data civil desse início),
tamanhos dos meses e a regra de aniversário suprimido. Os anos repetem a tabela de meses da
versão.

`checkCalendarSet` e o esquema estrito recusam:

- primeira versão fora do instante zero, com id diferente da época ou âncora diferente da data
  da época;
- mês vazio, tamanho de mês não positivo ou não inteiro;
- version ids repetidos, `validFrom` que não avança ou âncora que não é estritamente posterior à
  última data civil da versão anterior;
- regra de aniversário suprimido desconhecida.

Conversões:

- `dateOfInstant(calendar, instant)` usa a última versão cujo `validFrom` já começou. A primeira
  versão também resolve datas anteriores ao instante zero, como nascimentos de fundadores. Uma
  versão que não existe, um calendário inválido ou um dia fora da representação devolvem
  `INVALID_CALENDAR` ou `OUT_OF_RANGE`; um instante quebrado devolve `INVALID_INSTANT`.
- `instantOfDate(calendar, date, { version? })` devolve o primeiro instante do dia civil. Com
  versão explícita, usa só aquela tabela e recusa versão desconhecida com
  `UNKNOWN_CALENDAR_VERSION`. Sem versão, procura todas as tabelas que contenham a data; duas
  correspondências são `AMBIGUOUS_DATE` e nenhuma é `NONEXISTENT_DATE`. Data malformada é
  `INVALID_DATE`; estouro de inteiro é `OUT_OF_RANGE`.
- Uma reforma só acrescenta uma versão. Ela não remapeia instantes, fatos ou vencimentos já
  registrados, e as datas civis das versões não se sobrepõem.
- Todas as conversões são aritmética inteira pura: sem `Date`, sem `Math.random`, sem números
  quebrados e sem ordem implícita de iteração.

## 3. Aniversário, idade e data suprimida

O aniversário de um morador em um ano nominal usa o mês e o dia da data de nascimento, resolvidos
nas versões que cobrem os dias daquele ano. No ano do nascimento não há aniversário: a resposta é
`null`. Ano anterior ao nascimento é `BEFORE_BIRTH`.

A regra declarada nesta etapa é `NEXT_VALID_DAY`:

1. se o mês/dia nominal existe no ano, o aniversário é esse dia;
2. se não existe, é o primeiro dia existente do mesmo ano a partir do nominal;
3. se não houver mais nenhum dia existente no ano, é o último dia existente do ano.

O resultado indica `suppressed` quando a data observada difere do nominal. A regra é parte da
versão do calendário; uma versão futura pode declarar outra regra, mas versões já registradas
conservam a sua. A tabela de 365 dias usada nos testes de referência é um fixture, não uma regra
universal.

`ageInYears(calendar, birth, at)` devolve a diferença de anos civis, ajustada para baixo se `at`
ainda não chegou ao primeiro segundo do aniversário observado. A idade muda nesse primeiro
segundo, não na meia-noite implícita de outro fuso. Idade cronológica não fica no estado; nome,
faixa e rótulo de apresentação não são gravados nem lidos pela regra.

No caso de referência, o nascimento é no dia 68 do ano 1, mês 3, dia 10; a reforma começa no
instante do dia 1.163 e a nova tabela começa no ano 4, mês 3, dia 15, suprimindo os dias 10 a 14.
O aniversário do ano 4 cai no dia 15 com `suppressed` verdadeiro; a idade é 2 um segundo antes da
reforma e 3 no instante da reforma; no ano 5 o aniversário volta ao dia 10 nominal.

## 4. Identidades estáveis

- `ResidentId`, `HouseholdId`, `PlaceId` e `VillageFactId` são inteiros seguros ≥ 0, sequenciais
  por tipo, contados na ordem de criação e nunca reciclados. `nextResident`, `nextHousehold`,
  `nextPlace` e `nextFact` só avançam. O contador no limite devolve `IDENTITY_EXHAUSTED`.
- `allocateVillageFact` reserva um fato. `registerHousehold`, `registerPlace` e `registerResident`
  exigem um fato já alocado e são idempotentes por `creationEvent`: repetir o mesmo fato devolve
  o mesmo id e o mesmo objeto de registro; mudar o conteúdo do mesmo residente é
  `CREATION_EVENT_CONFLICT`.
- O morador guarda `id`, `createdBy`, `bornAt` (instante absoluto ou `null`), `family` e
  `childOrdinal`. Família e ordinal aparecem juntos ou ambos ausentes; o ordinal começa em 1 e é
  único dentro da família. Família desconhecida é `UNKNOWN_HOUSEHOLD`; par incompleto ou ordinal
  inválido é `INVALID_BIRTH_KEY`; ordinal repetido é `CHILD_ORDINAL_TAKEN`.
- O agrupamento e a leitura do registro não mudam ids: dois homônimos em famílias diferentes
  recebem ids distintos, e o id de um residente segue a ordem de criação mesmo quando o arquivo é
  lido de trás para a frente.
- Nomes, pronomes, descrições e rótulos são apresentação e não entram no registro. O teste de
  homônimos confere que o JSON do registro não contém o nome usado na apresentação.
- `checkIdentityRegistry` confere contadores iguais aos tamanhos, ids sequenciais, eventos de
  criação únicos em cada coleção e já alocados, referências de família e ordinais locais válidos.
  Um registro persistido incoerente devolve `INVALID_IDENTITY_REGISTRY`.

## 5. Prazos e processamento único

- `contractDeadline(calendar, { id, contractedAt, dueDate })` fixa a versão vigente no instante
  da contratação, resolve a data devida nessa tabela e guarda o início do dia como instante
  absoluto. `ruleVersion` registra a tabela capturada. Data inexistente é `NONEXISTENT_DATE`;
  vencimento anterior à contratação é `BEFORE_CONTRACT`; estouro é `OUT_OF_RANGE`. Uma reforma
  posterior não move o vencimento já registrado.
- `emptyOccurrences` cria um `OccurrenceLedger` com listas ordenadas. `processBirthday` usa a
  chave `(residente, ano nominal)` e `processDeadline` usa o id do fato. O primeiro pedido marca
  e devolve `first: true`; o segundo devolve `first: false` e o mesmo ledger, sem depender da
  data nem da versão do calendário. Retomar antes ou depois de uma reforma não duplica o
  aniversário nem o prazo.
- O ledger é um valor imutável em memória nesta etapa. O formato persistido da campanha e do
  ledger pertence às tarefas de arquivo (ARQ-02 e ARQ-03), que devem validá-lo antes do uso.

## 6. Entrada externa e gravação

`parseCalendarSet` e `parseIdentityRegistry` são os portões para dados vindos de fora. Cada um
valida a forma com esquema Zod estrito e depois aplica a conferência semântica; qualquer falha
vira `INVALID_CALENDAR` ou `INVALID_IDENTITY_REGISTRY`, nunca leitura parcial. Um registro
salvo e relido em JSON volta igual.

O motor não faz I/O. Nesta etapa não existe arquivo nem rota de campanha da vila; a gravação
pertence ao servidor e às tarefas de arquivo futuras. Os esquemas e conversores já exportados
são o contrato que essas tarefas usarão. Nenhuma parte do navegador, nenhum rótulo de
apresentação e nenhuma mecânica econômica foram implementados aqui.

## 7. Casos de referência e testes

O fixture de `packages/engine/test/support/village.ts` declara:

- calendário de referência: época no ano 1, mês 1, dia 1; meses
  `31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31`;
- calendário reformado: mesma tabela até o instante do dia 1.163, quando começa a versão 2 com
  âncora no ano 4, mês 3, dia 15, suprimindo os dias 10 a 14 daquele mês;
- os valores de teste usam instantes e datas sintéticos; nenhum dado real, relógio, rede ou
  modelo.

Os testes de `packages/engine/src/village/` cobrem:

- conversão ida e volta de todos os dias dos 50 anos, com e sem reforma, e os limites do
  horizonte;
- virada de ano, primeiro e último segundo de um dia, instante inválido e data inexistente ou
  malformada;
- aniversário na fronteira do dia, idade antes e no aniversário, ano do nascimento sem
  aniversário, reforma no aniversário e retomada imediatamente antes e depois;
- dois homônimos em famílias diferentes, ids que nunca reciclam, chave local do filho, conflito
  de evento de criação, fatos e lugares;
- prazo capturado na versão vigente da contratação, data impossível, prazo anterior à
  contratação, processamento único de aniversário e prazo;
- esquemas de calendário e de registro, incluindo reforma desalinhada, datas repetidas, ids
  repetidos, regra desconhecida, contador incoerente e ordinal duplicado.

Comandos usados:

```text
npx vitest run --project engine src/village
npm run coverage
npm run coverage:diff
```

## 8. Decisões locais, limites e reversão

- **Decisões locais.** A regra `NEXT_VALID_DAY` usa o último dia existente do ano quando o
  nominal não tem nenhum dia posterior; a idade muda no primeiro segundo do aniversário
  observado; a primeira versão do calendário estende as datas para antes do instante zero para
  permitir nascimentos de fundadores; o registro de ocorrências usa chaves estáveis, nunca
  datas.
- **Limites.** Não há apresentação, faixa etária, economia, agenda nem persistência de
  campanha nesta etapa. O ledger ainda não tem esquema de persistência; o servidor não tem rota
  ou formato de campanha da vila. O calendário de referência de 365 dias é um caso de teste.
- **Reversão.** Remover o módulo e a exportação de `@ai-fantasy/engine` não altera sessões,
  campanhas ou formatos existentes, porque nada da vila foi gravado. Se uma versão futura já
  tiver dados gravados, a reversão mantém o leitor da versão e a última campanha íntegra; não há
  migração destrutiva.

## 9. Referências

- [Contrato observável da vila](<../architecture/village.md>), §3.2 e §3.4.
- [ADR 0034](<../architecture/adr/0034-village-civil-time-and-identities.md>).
- [Modelo de simulação](<../architecture/simulation-model.md>), §18.
- [Pesquisa, R04 e R09](<../studies/AI-Fantasy-Pesquisa.md>).
- [Testes e cenários](<test-backlog.md>) e [estratégia de testes](<testing-strategy.md>).
