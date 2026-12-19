# ADR 0034 — Tempo civil versionado e identidade estável da vila

- **Status:** Proposto
- **Data:** 2026-12-19
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0033](<0033-village-and-world.md>), TEM-01, D-36 a D-43,
  [contrato da vila](<../village.md>) §3.2 e §3.4,
  [tempo civil e identidade estável](<../../engineering/village-time.md>)

## Contexto

A primeira entrega da vila precisa cobrir cinquenta anos da mesma campanha, com pausas e
retomadas exatas, várias histórias simultâneas e pessoas que conservam a identidade quando o
foco muda. O contrato observável fixa o que deve ser verdade — identidade imutável e nunca
reciclada, época imutável com segundos inteiros, calendário civil versionado, idade derivada e
aniversário suprimido com regra declarada —, mas não escolhe a representação, as conversões nem
o tratamento de datas suprimidas. É preciso fixá-los antes de TEM-02 e TEM-03 construírem
sorteios e agendas sobre eles.

O modo de conversa não serve de relógio: ele mede a fatia em ticks de cinco segundos e guarda a
idade como faixa de apresentação. A vila precisa de uma origem absoluta, de um calendário que
possa ser reformado sem reescrever o passado e de identidades que não dependam da ordem de
leitura do arquivo. O núcleo continua puro, determinístico, sem relógio nem números quebrados no
estado.

## Decisão

1. **Instante inteiro.** O tempo é um inteiro seguro de segundos desde a época imutável da
   campanha, marcado por `Instant` e validado por `toInstant`. Um dia tem 86.400 segundos; não há
   segundo intercalar. O dia civil é o quociente inteiro para baixo `floorDiv(instant, 86400)`.
   O primeiro horizonte de referência é 50 anos de 365 dias: 18.250 dias e 1.576.800.000
   segundos. O dia declarado pela época é o instante zero.
2. **Calendário como conjunto ordenado de versões.** Cada `CalendarVersion` tem id, início de
   vigência no início de um dia, âncora civil, lista de meses e a regra declarada para
   aniversário suprimido. A primeira versão começa no instante zero e a âncora dela é a data da
   época; versões posteriores começam depois e têm âncora estritamente posterior à última data
   civil da versão anterior, de modo que as datas civis são disjuntas. Uma reforma só acrescenta
   uma tabela; não remapeia instantes, fatos ou vencimentos já registrados. A conversão de um
   instante usa a versão vigente nele; a de uma data procura a versão que a contém e devolve
   erro tipado para data inexistente, ambígua, versão desconhecida, calendário inválido ou
   estouro da representação.
3. **Aniversário e idade derivados.** O aniversário de um morador em um ano nominal usa o
   mês/dia do nascimento original, resolvido na versão vigente para os dias daquele ano. A regra
   declarada `NEXT_VALID_DAY` escolhe o primeiro dia existente do ano a partir do dia nominal; se
   não houver nenhum, escolhe o último dia existente do ano. No ano do nascimento não há
   aniversário. A idade cronológica é a diferença de anos civis entre a data do nascimento e a
   data consultada, ajustada para baixo enquanto o aniversário observado daquele ano ainda não
   chegou; ela muda no primeiro segundo do aniversário observado e não é armazenada. Nome, faixa
   e rótulo de idade são apresentação e ficam fora do estado.
4. **Identidades estáveis.** Moradores, domicílios, lugares e fatos recebem ids inteiros seguros
   ≥ 0, sequenciais por tipo na ordem de criação, com contadores que só avançam e nunca
   reciclam. O registro é idempotente pelo fato de criação: repetir o mesmo fato devolve o mesmo
   id sem consumir outra identidade; o mesmo fato com outro conteúdo é conflito. O morador liga o
   id ao fato de criação, ao instante absoluto de nascimento quando conhecido e, no nascimento,
   à família e ao ordinal local do filho (a partir de 1, único na família). Duas pessoas com o
   mesmo nome continuam ids distintos porque o nome nunca entra no estado.
5. **Aniversários e prazos processados uma vez.** O aniversário tem chave estável
   `(morador, ano nominal)`; o vencimento tem a chave do fato que o criou. Um registro próprio
   de ocorrências processadas conserva essas chaves e recusa a segunda tentativa, sem depender
   da data nem da versão do calendário. Um contrato fixa, na contratação, a versão vigente, a
   data devida nessa tabela e o instante absoluto do início do dia devido; uma reforma posterior
   não move o vencimento registrado.
6. **Esquemas na fronteira.** Calendário e registro de identidades persistidos são validados por
   esquemas estritos e conferências semânticas antes do uso; falha é valor de erro, nunca leitura
   parcial. O motor não lê nem grava arquivos: a gravação da campanha da vila pertence às tarefas
   de arquivo e ao servidor. Nesta etapa não há arquivo nem rota de campanha da vila; os
   esquemas do motor são o portão que a gravação usará.

## Consequências

### Positivas

- A conversão é aritmética inteira e reprodutível em qualquer máquina, sem fuso, relógio ou
  locale.
- Uma reforma acrescenta uma tabela que preserva o passado; os fatos e prazos aceitos continuam
  legíveis na versão em que nasceram.
- Aniversário e vencimento têm chaves estáveis, então retomar antes ou depois de uma reforma não
  duplica eventos.
- Nome e rótulo de idade não contaminam o estado causal; a idade é derivada da regra civil.
- A validação de esquema recusa contadores inconsistentes, ids reciclados, versões sobrepostas e
  datas fora de ordem antes que qualquer conversão as use.

### Negativas / custos

- O calendário declarado é mais verboso que uma data do relógio do sistema; a fundação precisa
  fornecer a tabela e a época.
- Só a regra `NEXT_VALID_DAY` está implementada. Uma regra nova exige outra versão declarada, não
  uma mudança silenciosa na tabela antiga.
- A gravação e a leitura do ledger de ocorrências e da campanha ainda não existem; ficam para as
  tarefas de arquivo, que precisam validar esses documentos do mesmo modo.

### Riscos

- Um calendário malformado passado sem validação de esquema poderia produzir conversões
  silenciosas; a fronteira de entrada precisa continuar usando `parseCalendarSet` e
  `parseIdentityRegistry`.
- Uma regra de aniversário suprimido escolhida por versão é parte do histórico: mudar a tabela de
  uma versão já registrada invalidaria os aniversários já resolvidos. A regra só muda em versão
  nova.
- Os contadores são inteiros seguros; um contador no limite devolve `IDENTITY_EXHAUSTED` em vez
  de reutilizar ids. O horizonte de 50 anos fica muito abaixo desse limite.

## Alternativas consideradas

- **Usar `Date` ou timestamps do sistema.** Rejeitado: dependem de relógio, fuso e locale, têm
  precisão quebrada e contrariam o determinismo do motor.
- **Guardar idade ou faixa etária como estado.** Rejeitado: a idade cronológica é derivada da
  data de nascimento e da regra civil; o rótulo muda com a apresentação e não deve alterar
  comportamento. O modo de conversa continua com sua faixa de apresentação.
- **Calendário único e mutável com regra fixa de 29 de fevereiro.** Rejeitado: o produto admite
  calendários declarados pela fundação, e uma reforma mutável remapearia fatos já registrados. O
  caso de referência de 365 dias é um fixture de teste, não uma regra universal.
- **Aniversário suprimido simplesmente ignorado ou movido para o ano seguinte.** Rejeitado: a
  idade não avançaria de forma previsível e o aniversário poderia duplicar a chave do ano
  seguinte. A regra declarada fixa primeiro o próximo dia existente do mesmo ano e, na falta
  dele, o último dia existente.
- **Ids derivados de nomes ou da ordem de leitura.** Rejeitado: nomes são apresentação, duas
  pessoas podem ter o mesmo nome e a ordem de leitura de um arquivo não pode mudar a identidade.

## Critérios de verificação

- Todo dia de cada um dos 50 anos de referência, com e sem reforma, converte instante → data →
  instante e preserva o dia; o primeiro e o último segundo de cada dia caem na mesma data.
- A virada de ano, o aniversário na fronteira do dia, dois homônimos em famílias diferentes e a
  reforma no dia do aniversário, retomada imediatamente antes e depois, têm teste que falha se a
  regra mudar.
- Ids não são reciclados, o mesmo fato de criação não consome nova identidade e os contadores
  recusam estados inconsistentes ao serem lidos de volta.
- O mesmo aniversário (morador, ano) e o mesmo vencimento (fato) são processados uma única vez;
  o vencimento guarda a versão vigente na contratação.
- Instantes, datas, versões e registros inválidos devolvem erro tipado; dados externos passam por
  esquema antes de qualquer uso.
- Evidência: `npx vitest run --project engine src/village`, `npm run coverage` e
  `npm run coverage:diff` estão verdes. O controle de dependências do
  [ADR 0033](<0033-village-and-world.md>) continua sem chamadas de modelo no motor.

## Referências

- [Contrato observável da vila](<../village.md>), §3.2 e §3.4.
- [Tempo civil e identidade estável](<../../engineering/village-time.md>).
- [Vila e mundo: coordenar a vida de uma vila](<0033-village-and-world.md>).
- [Modelo de simulação](<../simulation-model.md>), §18 (invariantes do motor).
- [Pesquisa, R04 e R09](<../../studies/AI-Fantasy-Pesquisa.md>).
