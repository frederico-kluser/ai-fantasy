# ADR 0048 — Separar título, uso, posse e ocupação na vila

- **Status:** Proposto
- **Data:** 2026-12-19
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0033](<0033-village-and-world.md>),
  [ADR 0034](<0034-village-civil-time-and-identities.md>),
  [ADR 0037](<0037-village-transactions.md>),
  [ADR 0039](<0039-village-archive-and-projections.md>),
  [ADR 0040](<0040-village-foundation-and-households.md>),
  [ADR 0042](<0042-village-visits-and-local-encounters.md>),
  [ADR 0043](<0043-village-ledgers.md>), R10, R14,
  [contrato da vila](<../village.md>) §3.2, §3.4, §5 e §8,
  [direitos de moradia](<../../engineering/village-rights.md>)

## Contexto

A fundação de LAR-01 separa presença, residência, propriedade e acesso no
instante zero, mas um estado posterior precisa responder quem é dono de uma
casa, quem mora nela, quem tem direito de usar ou custodiar o lugar, com que
vigência, quais direitos a venda de um título preserva e quando um morador
soube de uma mudança. Um campo único de "casa" apagaria direitos vigentes ao
transferir o título, confundiria posse com moradia e impediria explicar por que
uma pessoa continua existindo depois de perder o lugar onde morava.

R10 fixa que título, custódia, ocupação, uso com prazo e capacidade são
distintos e que uma venda pode preservar a cláusula de uso de outra pessoa. A
situação de exemplo do moinho mostra que a data em que o irmão descobre a
cláusula não altera a vigência do direito. O caso doméstico não pede mercado
completo nem sucessão patrimonial; pede um registro auditável de direitos e
transições de ocupação.

## Decisão

1. **Registro separado e versionado.** `VillageHousing` guarda custos
   declarados, direitos em ordem de id, transições como fatos, notícias de
   conhecimento e `nextRight`. O registro parte dos vínculos da fundação no
   instante zero e não reescreve a fundação. A forma é validada por
   `villageHousingSchema`; `parseVillageHousing` e `checkVillageHousing`
   conferem versão, referências e invariantes.
2. **Quatro direitos distintos.** `TITLE` cobre o lugar inteiro e tem um único
   titular ativo por lugar; `USE` cobre moradia (`DWELLING`) ou trabalho
   (`WORK`); `POSSESSION` cobre custódia (`CUSTODY`); `OCCUPANCY` é o direito de
   morar. Cada direito tem titular, escopo, vigência `[from, until)`,
   autorização de transferência (`HOLDER` ou `NONE`), causas de encerramento
   permitidas e `end` opcional com causa, instante e fato.
3. **Causa válida é a única porta de encerramento.** O título só admite
   `TRANSFER`; a ocupação admite `CONTRACT_END`, `VOLUNTARY_EXIT`, `EVICTION` e
   `TERM_END`, nunca `TRANSFER`; uso e posse aceitam um subconjunto não vazio de
   `TRANSFER`, `CONTRACT_END`, `VOLUNTARY_EXIT` e `TERM_END`. O termo de
   vigência encerra por `TERM_END` sem apagar o direito do registro.
4. **Convite, coabitação, mudança, saída e expulsão.** Só o titular ativo
   concede uso ou posse a outro morador; um `USE` `DWELLING` é o convite. A
   mudança com dependentes exige filhos diretos do principal morando com ele e
   autorização do destino por título entre os moventes ou pelo uso `DWELLING` do
   principal. A saída é do próprio ocupante. A expulsão exige o titular ativo do
   lugar e uma ocupação que admita `EVICTION`. Nenhum morador é removido.
5. **Transferência preserva direitos.** `transferHousingTitle` encerra o título
   do vendedor, cria o título do comprador em `effectiveAt` e não toca uso, posse
   ou ocupação, salvo direitos listados em `endRights` que admitam `TRANSFER`
   por contrato. Pedir o fim de uma ocupação é `RESIDENT_ERASED`; título futuro
   que se sobreponha é `TITLE_CONFLICT`; os erros carregam a cadeia de direitos
   conferida.
6. **Efeito e conhecimento separados.** Cada transição tem `effectiveAt` e cada
   direito tem sua vigência. `recordHousingNotice` grava o fato de um morador ter
   aprendido sobre uma transição ou um direito em `learnedAt`; a notícia não
   altera datas, titularidade nem validade.
7. **Leitura por casa, morador e período.** `houseSummary` dá proprietário,
   ocupantes, direitos, custo e capacidade; `housingSituation` mostra se o
   morador está morando, seus direitos e as alternativas de casas com capacidade
   livre; `rightsAt`, `rightsInPeriod`, `transitionsInPeriod` e
   `occupancyTransitionsOf` leem o registro por período. Alternativas são
   capacidade observável, não oferta.
8. **Caso doméstico e fronteira.** O caso reproduzível usa as duas famílias de
   LAR-01. Ficam fora mercado completo, preços, aluguel executado, dívida,
   herança, sucessão patrimonial, rotas, persistência e qualquer modelo. O
   pagamento e a partilha pertencem às tarefas econômicas seguintes.

## Consequências

### Positivas

- Uma casa ocupada pode ser vendida sem apagar moradores: o comprador recebe o
  título, os ocupantes mantêm a ocupação e o uso contratual continua vigente até
  a causa válida.
- A cadeia de direitos explica recusas de transferência e expulsão, e o estado
  anterior fica intacto quando o ato é recusado.
- A data de efeito e a data de conhecimento são observáveis separadamente, sem
  transformar notícia em condição de validade.
- A fundação, as visitas e os livros permanecem independentes; o registro não
  exige reescrever LAR-01, LAR-02 ou LAR-04.

### Negativas / custos

- O registro é outro estado a conferir e a manter; a conferência sobreposta de
  título, ocupação e capacidade é quadrática nas listas pequenas.
- O convite é um direito de uso e a ocupação nasce na mudança; o chamador
  precisa ordenar os dois atos para representar coabitação com datas distintas.
- O custo declarado por casa ainda não é pago nem ligado a uma conta; a ligação
  com LAR-04 e com o mercado fica para ECO-04/ECO-05/ECO-06.

### Riscos

- Se uma regra futura encerrar ocupação por venda ou expulsão sem conferir a
  causa, o critério de que todo direito vigente persiste se perde; a revisão
  deve conferir `endCauses` e a cadeia dos erros.
- Se o convite for confundido com entrada (`allowed`), presença (LAR-02) ou
  propriedade, a separação deste ADR se rompe; a revisão deve manter as quatro
  relações e as quatro noções distintas.
- O estado não persiste nesta etapa; quando ARQ-04 o gravar, a versão do
  esquema e a recusa de versão desconhecida precisam ser mantidas.

## Alternativas consideradas

- **Guardar ocupantes dentro do título.** Rejeitada: a venda apagaria os
  moradores e repetiria o campo único de "casa" que LAR-01 separou.
- **Permitir que a transferência encerre qualquer direito do lugar.** Rejeitada:
  destrói cláusulas de uso e moradia vigentes e contraria R10.
- **Fazer da expulsão um ato de qualquer morador.** Rejeitada: não há autoridade
  explícita; o titular do lugar e a causa do direito de ocupação são a regra
  local mínima verificável.
- **Representar conhecimento junto da vigência.** Rejeitada: confunde a data em
  que o direito vale com a data em que alguém soube dele e impediria testar a
  cláusula descoberta depois da venda.
- **Implementar aluguel, preços e herança agora.** Rejeitada: pertencem a
  ECO-01, ECO-04, ECO-06 e ECO-07/ECO-08; o caso doméstico só precisa de custos
  declarados e da capacidade.

## Autorização no instante do fato

A versão 1 ainda não publicada registra em `actor` quem solicitou cada ato.
A validação parte dos direitos da fundação e refaz as autorizações por
`(effectiveAt, fact)`. Primeiro exclui os prazos vencidos, confere a autoridade
e os direitos a encerrar e só então aplica a transição. Dois fatos simultâneos
têm desempate pelo ID, mesmo se o direito intermediário durar zero segundos.
Uma alteração retroativa que retire a única autorização de um ato já aceito
é recusada e aponta o fato afetado. A mesma regra vale para a importação.

## Critérios de verificação

- Vender casa ocupada preserva os ocupantes e o comprador vira o titular único.
- Vender título com uso ativo e tentar revogá-lo sem cláusula devolve
  `RIGHT_NOT_ENDABLE` com a cadeia; o título e o uso ficam intactos. Com a
  cláusula `TRANSFER`, o uso encerra por `TRANSFER` e a ocupação permanece.
- Pedir o fim de uma ocupação na transferência devolve `RESIDENT_ERASED`; a
  tentativa de um título sobreposto devolve `TITLE_CONFLICT`.
- Expulsão pedida por quem não é titular devolve `EVICTION_NOT_AUTHORIZED` com a
  cadeia; a expulsão autorizada encerra só a ocupação e o expulso continua no
  registro com situação e alternativas observáveis.
- Mudar com dependente preserva os ids, encerra as ocupações antigas por
  `VOLUNTARY_EXIT` e cria ocupações no destino; destino cheio devolve
  `CAPACITY_EXCEEDED`.
- Notícias em datas diferentes não mudam data de efeito, titularidade nem
  vigência; o registro por período devolve os direitos e as transições certas.
- O estado fecha por `checkVillageHousing`, volta por JSON com
  `parseVillageHousing` e recusa versão desconhecida e campo de apresentação.

## Reversão

Reverter o PR remove o módulo `housing*.ts`, suas exportações, o caso em
`eval/village/housing`, os testes e a documentação, sem migrar fundações,
sessões ou campanhas existentes, porque nenhum estado de direitos foi persistido
nesta etapa. Se uma versão futura gravar estados, a reversão mantém o leitor da
versão e a última revisão íntegra, sem leitura permissiva nem migração
destrutiva.
