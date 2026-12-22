# Direitos de moradia, uso, posse e título da vila

> **LAR-05 · 2026-12-19.** Fixa o registro de direitos de moradia sobre a vila:
> título exclusivo, uso, posse e ocupação independentes, convite, coabitação,
> mudança com dependentes, saída voluntária, expulsão, venda de título que
> preserva direitos vigentes e notícias separadas da data de efeito. O contrato
> observável está no [contrato da vila](<../architecture/village.md>) §3.2, §3.4,
> §5 e §8; a decisão estrutural está no
> [ADR 0048](<../architecture/adr/0048-village-housing-rights.md>). O módulo fica
> em `packages/engine/src/village/housing*.ts` e é exportado por
> `@ai-fantasy/engine`. A fundação é a de [LAR-01](<village-foundation.md>); as
> visitas, a presença e os encontros são os de
> [LAR-02](<village-visits.md>); os livros, as reservas e as obrigações
> financeiras são os de [LAR-04](<village-ledgers.md>). A evidência está em
> [verificação dos direitos](<../evaluation/2026-12-22-lar-05-village-rights.md>)
> e o caso reproduzível em [eval/village/housing](<../../eval/village/housing/README.md>).

## 1. Escopo e autoridade

A fundação de LAR-01 declara presença, residência, propriedade e acesso no
instante zero. Este contrato **não** reescreve a fundação: abre um estado
próprio de direitos sobre as casas e lugares, derivado da fundação e das
entradas tipadas. A tabela abaixo fixa as quatro noções que não podem ser
confundidas.

| Noção | Direito | O que decide |
| --- | --- | --- |
| **Propriedade** | `TITLE` | Um titular exclusivo por lugar em cada instante. O título pode ser transferido pelo titular; transferir o título não apaga os outros direitos. |
| **Uso** | `USE` | Um direito contratual de usar o lugar para `DWELLING` (morar) ou `WORK` (trabalhar), com vigência e causas de encerramento declaradas. Um uso `DWELLING` concedido pelo titular é o convite para morar. |
| **Posse** | `POSSESSION` | Custódia física do lugar (`CUSTODY`), separada do título, do uso e da ocupação. Não decorre da presença nem da propriedade. |
| **Moradia** | `OCCUPANCY` | O direito de residir no lugar. É criado pela mudança e encerrado por saída voluntária, expulsão, termo ou contrato; nunca é encerrado por uma transferência de título. |

Presença física continua sendo de LAR-02 (`places[].occupancy` e a agenda de
estadias); morar não é estar fisicamente presente. Acesso (`allowed`) também
continua na fundação: um direito de moradia não acrescenta nem retira entrada.
Custos, preços, pagamento de aluguel, dívidas, mercado completo, herança e
sucessão patrimonial ficam fora desta etapa; o caso doméstico cobre apenas o
necessário aos critérios de LAR-05. Rotas físicas e mapa contínuo continuam
fora do contrato da vila.

**Sinal de bloqueio.** Uma transferência apaga um morador ou cria titularidade
conflitante; uma expulsão sem poder é aceita; um morador desaparece do registro.
**Retomada.** Recusar o ato com o erro tipado que nomeia a cadeia de direitos,
preservar o estado anterior e repetir o caso afetado com a evidência anexada.

## 2. Estado canônico e versão

`HOUSING_FORMAT_VERSION` é 1. O estado `VillageHousing` tem:

| Campo | Conteúdo |
| --- | --- |
| `formatVersion` | 1. Versão desconhecida devolve `UNSUPPORTED_HOUSING_VERSION`. |
| `costs` | Custo inteiro declarado por casa, ordenado por lugar e sem repetição. |
| `rights` | Todos os direitos já criados, em ordem de id; ids são densos, crescentes e nunca reciclados. |
| `transitions` | Fatos de transição, ordenados por `fact`. |
| `notices` | Notícias de conhecimento, ordenadas por `fact` e distintas dos fatos de transição. |
| `nextRight` | Próximo id de direito livre; só avança. |

Cada direito (`HousingRight`) tem `id`, `kind`, `holder`, `place`, `scope`,
`from`, `until`, `transfer`, `endCauses` e `end`. `from` e `until` formam a
vigência `[from, until)`; `until: null` é termo aberto. `end` registra um
encerramento anterior ao termo com `cause`, `at` e `fact`. `endCauses` é o
conjunto contratual ordenado de causas que podem encerrar o direito; `transfer`
é `HOLDER` para o título e `NONE` para uso, posse e ocupação. Um direito está
ativo num instante se `from <= t < until` (quando houver `until`) e
`t < end.at` (quando houver `end`). O encerramento pelo termo é derivado de
`until` com a causa `TERM_END`.

Escopos permitidos: `TITLE` usa `WHOLE`; `USE` usa `DWELLING` ou `WORK`;
`POSSESSION` usa `CUSTODY`; `OCCUPANCY` usa `DWELLING`. O título admite apenas
`TRANSFER` como causa; a ocupação admite `CONTRACT_END`, `VOLUNTARY_EXIT`,
`EVICTION` e `TERM_END`, nunca `TRANSFER`; uso e posse aceitam um subconjunto
não vazio de `TRANSFER`, `CONTRACT_END`, `VOLUNTARY_EXIT` e `TERM_END`.

A **cadeia de direitos** de um lugar e instante é a lista dos direitos ativos
ordenada por espécie (título, uso, posse, ocupação) e por id. Os erros que
citam direitos guardam essa cadeia em `chain`, permitindo explicar exatamente
quais direitos foram conferidos.

O estado fecha por `checkVillageHousing(foundation, housing)` e por
`parseVillageHousing(raw, foundation)`. O esquema estrito recusa campo
desconhecido e dado de apresentação. A conferência verifica ids densos,
existência de moradores e lugares, escopos, causas, transições, notícias,
referências de encerramento, exclusividade de título em todo instante, no
máximo uma ocupação ativa por morador em todo instante e a capacidade de cada
casa em todo instante. As transições também precisam ter criados e encerrados
em ordem, moradores afetados iguais aos titulares dos direitos tocados e causa
compatível com a espécie e o tipo do fato.

## 3. Abertura, custos e capacidade

`createVillageHousing(foundation, opening)` abre o registro do instante zero:
cada vínculo de propriedade da fundação vira um direito `TITLE` com titular do
vínculo e escopo `WHOLE`; cada vínculo de residência vira um direito
`OCCUPANCY` no lugar da casa do domicílio. Presença, acesso, parentesco e a
própria fundação não mudam. O documento de abertura
`VillageHousingOpening` declara `costs`: custos inteiros não negativos de casas
`HOME` existentes, ordenados por lugar. `parseVillageHousingOpening` valida a
forma e a ordem; custo de lugar inexistente ou que não é casa é
`INVALID_HOUSING_OPENING`.

A capacidade é a do lugar na fundação (`places[].capacity`). Ela limita a
contagem de direitos `OCCUPANCY` ativos em qualquer instante, inclusive quando
vários direitos começam no mesmo instante. Um morador tem no máximo uma
ocupação ativa por vez (`OCCUPANCY_CONFLICT`); um lugar tem no máximo um título
ativo por vez (`TITLE_CONFLICT`). Uma casa vazia pode continuar sem título e
sem ocupantes.

`houseSummary(foundation, housing, place, at)` devolve, para uma casa, o
proprietário ativo (ou `null`), os ocupantes ativos ordenados, os direitos
ativos, o custo declarado e a capacidade. `housingSituation(foundation, housing,
resident, at)` devolve se o morador está morando (`housed`), suas casas
ativas, seus direitos ativos e as **alternativas**: outras casas `HOME` com
capacidade livre no instante, com lugar, capacidade, vagas livres, custo e
proprietário ativos. As alternativas são uma observação de capacidade, não uma
oferta nem uma promessa de acesso.

### Origem e integridade dos direitos

Na leitura, confira o prefixo de títulos e ocupações com a fundação. Os títulos
só terminam por transferência. Toda ocupação termina por um fato explícito.
Uma concessão com prazo deve admitir `TERM_END`. Todo direito após a abertura
precisa de uma única transição que o criou. A data de início de um direito
também pode ser a de encerramento. Nesse caso o intervalo é vazio e o fato
continua no histórico, sem vigência em consultas por período.

## 4. Transições e regras locais

Cada operação recebe um `fact` (`VillageFactId`) estável, único entre transições
e notícias; um fato já usado devolve `FACT_EXISTS` sem efeito. Uma transição
`HousingTransition` tem `fact`, `actor`, `kind`, `place`, `effectiveAt`, `created`,
`ended`, `residents` e `cause`. Os tipos fechados são:

| `kind` | Efeito | `cause` |
| --- | --- | --- |
| `GRANT` | Cria direitos `USE` ou `POSSESSION`. | `null`. |
| `TRANSFER` | Encerra o título do vendedor e eventuais direitos contratuais; cria o título do comprador. | `TRANSFER`. |
| `MOVE` | Encerra a ocupação dos moventes no lugar de origem e cria a ocupação no destino. | `VOLUNTARY_EXIT`. |
| `BIRTH` | Abre uma ocupação para a criança no fato de criação, na casa ocupada pela pessoa do caso de [VID-05](<village-births.md>). Exige vaga e família de residência compatível. | Nenhuma. |
| `EXIT` | Encerra a ocupação do próprio titular. | `VOLUNTARY_EXIT`. |
| `EVICTION` | Encerra a ocupação por decisão do titular do lugar. | `EVICTION`. |

A conferência reconstitui a autorização de cada `actor` na ordem de
`effectiveAt` e, no empate, de `fact`. Direitos da fundação precedem os
demais fatos. Uma alteração retroativa que invalide uma decisão posterior é
recusada por inteiro. A falha aponta o fato afetado. O conjunto de pessoas
afetadas em `residents` continua separado do autor da decisão.

As regras locais explícitas são:

1. **Convite (`grantHousingRight`).** Só o titular ativo do lugar pode conceder
   `USE` ou `POSSESSION` a outro morador; o concessionário não pode ser o próprio
   concedente. A vigência precisa ser válida e as `endCauses` um subconjunto não
   vazio das causas permitidas. Conceder sem o título devolve `TITLE_REQUIRED`
   com a cadeia do lugar. Um `USE` de escopo `DWELLING` é o convite para morar.
2. **Coabitação e mudança (`moveWithDependents`).** O morador principal e seus
   dependentes explícitos, em ordem crescente e sem repetição, encerram cada um
   sua ocupação ativa no mesmo lugar por `VOLUNTARY_EXIT` e recebem ocupação
   nova no destino. Dependente é filho direto do principal no parentesco da
   fundação e precisa morar junto com ele. O destino precisa ser uma casa
   (`HOME`); um dos moradores em mudança precisa ter o título do destino ou o principal precisa ter um `USE`
   `DWELLING` ativo ali. Sem autorização, o erro é `MOVE_NOT_AUTHORIZED` com a
   cadeia do destino. Mudar para o mesmo lugar é `INVALID_INPUT`. Capacidade e
   conflito de ocupação são conferidos contra o estado candidato inteiro.
3. **Saída voluntária (`exitHousing`).** O próprio morador encerra sua ocupação
   por `VOLUNTARY_EXIT` quando a causa está autorizada. Quem não tem ocupação
   ativa recebe `NO_OCCUPANCY`. Ninguém é removido do registro de identidades.
4. **Expulsão (`evictResident`).** Só o titular ativo do lugar pode expulsar um
   ocupante; outro solicitante recebe `EVICTION_NOT_AUTHORIZED` com a cadeia. A
   ocupação precisa admitir `EVICTION`; caso contrário o erro é
   `RIGHT_NOT_ENDABLE`. A expulsão encerra só o direito de ocupação indicado e
   preserva título, uso, posse, identidade e os demais direitos do expulso.
5. **Venda do título (`transferHousingTitle`).** O vendedor precisa ser o
   titular ativo e o título precisa ter `transfer: HOLDER`. Uma transferência
   preserva todos os direitos vigentes que não forem encerrados por causa
   contratual. Cada direito listado em `endRights` precisa estar ativo no lugar
   e admitir `TRANSFER` em `endCauses`; sem essa cláusula o erro é
   `RIGHT_NOT_ENDABLE` com a cadeia. Direito `OCCUPANCY` nunca pode ser
   encerrado pela transferência: tentar isso é `RESIDENT_ERASED` com a cadeia e
   nenhum efeito. Um título futuro que se sobreponha ao título do comprador é
   `TITLE_CONFLICT` com a cadeia conflitante. O título do vendedor termina em
   `effectiveAt` e o do comprador começa em `effectiveAt`, de modo que em
   qualquer instante existe no máximo um titular ativo.
6. **Notícia (`recordHousingNotice`).** Uma notícia registra que um morador
   soube de uma transição ou de um direito em `learnedAt`. Ela não muda vigência,
   data de efeito, titular nem qualquer direito; apenas acrescenta conhecimento
   observável. O fato da notícia é distinto dos fatos de transição.

Todas as operações validam o estado atual, constroem o estado candidato e o
conferem por inteiro antes de devolver `{ housing, transition }`. Uma recusa
devolve o diagnóstico tipado e deixa o estado de entrada intacto.

## 5. Registro por período e transições de ocupação

- `rightsAt(housing, at)` lê os direitos ativos no instante.
- `rightsInPeriod(housing, from, until)` lê os direitos cuja vigência ativa
  cruza `[from, until)`; `until: null` é período aberto e intervalo invertido
  devolve lista vazia.
- `rightsOfResident(housing, resident, at)` lê os direitos ativos do morador.
- `rightsChainOfPlace(housing, place, at)` devolve ids da cadeia ordenada.
- `transitionsInPeriod(housing, from, until)` devolve transições com
  `from <= effectiveAt < until`, ordenadas por data de efeito e fato.
- `occupancyTransitionsOf(housing, resident)` devolve as transições de
  ocupação que tocaram o morador, na mesma ordem.
- `noticesOfResident(housing, resident)` devolve as notícias do morador por
  `learnedAt` e fato.
- `houseSummary` e `housingSituation` completam a leitura de casa e morador;
  id desconhecido devolve `null` ou lista vazia, sem lançar erro.

A data de efeito de uma transição ou de um direito e a data em que um morador
soube dela são independentes. A venda do título pode valer em 1.000 e a notícia
da cláusula chegar em 3.000: o direito continua válido desde a data de efeito, e
quem ainda não recebeu a notícia simplesmente não a conhece. A notícia não é
pré-condição de validade nem de transferência.

## 6. Erros e diagnósticos

Os erros esperados são valores `HousingError`, com `code` e os campos
aplicáveis (`field`, `fact`, `right`, `chain`, `resident`, `holder`, `place`,
`capacity` e `count`): `UNSUPPORTED_HOUSING_VERSION`, `INVALID_HOUSING`,
`INVALID_HOUSING_OPENING`, `INVALID_FOUNDATION`, `INVALID_INPUT`,
`FACT_EXISTS`, `INVALID_RIGHT`, `UNKNOWN_RESIDENT`, `UNKNOWN_PLACE`,
`UNKNOWN_RIGHT`, `UNKNOWN_TRANSITION`, `TITLE_REQUIRED`,
`TRANSFER_NOT_AUTHORIZED`, `EVICTION_NOT_AUTHORIZED`, `MOVE_NOT_AUTHORIZED`,
`NO_OCCUPANCY`, `INVALID_DEPENDENT`, `RIGHT_NOT_ENDABLE`, `RESIDENT_ERASED`,
`TITLE_CONFLICT`, `CAPACITY_EXCEEDED` e `OCCUPANCY_CONFLICT`.

Os erros de transferência (`RIGHT_NOT_ENDABLE`, `RESIDENT_ERASED`,
`TITLE_CONFLICT`, `TRANSFER_NOT_AUTHORIZED`), de expulsão
(`EVICTION_NOT_AUTHORIZED`), de convite (`TITLE_REQUIRED`) e de mudança
(`NO_OCCUPANCY`, `INVALID_DEPENDENT`, `MOVE_NOT_AUTHORIZED`,
`CAPACITY_EXCEEDED`) carregam `chain` quando há direitos a nomear. Para um
caso de teste, a cadeia é a de `rightsChainOfPlace` no lugar e instante
conferidos. Exemplo de bloqueio: vender a casa 0 com o uso do morador 3 ativo e
sem cláusula de transferência devolve `RIGHT_NOT_ENDABLE` com a cadeia
`[título, uso, ocupações]`; a casa continua do vendedor e o uso continua ativo.

## 7. Casos de referência, testes e reprodução

A retomada do PR #112 acrescenta os seguintes controles de importação e reprodução.

- Registrar os hashes da abertura e do encerramento com o mesmo perfil, além da igualdade dos estados após leitura.

- Conferir o autor de cada ato na data de efeito, incluindo venda que invalidaria convite anterior a uma mudança já registrada.
- Recusar uma venda simulada ao próprio titular e uma expulsão importada com autor sem título.
- Recusar um arquivo que apaga uma ocupação da fundação ou troca o titular inicial.
- Recusar título com expiração implícita e direito concedido sem fato de origem.
- Recusar concessão com prazo se o contrato exclui `TERM_END`.
- Manter no histórico os dois fatos de uma revenda simultânea e omitir o título intermediário das consultas de vigência.

Os testes de `packages/engine/src/village/housing.test.ts` cobrem o caso
doméstico de duas famílias:

- vender casa ocupada: o comprador vira titular, os quatro ocupantes continuam
  morando e o fato `TRANSFER` encerra o título do vendedor;
- vender com direito de uso ativo e tentar revogá-lo sem causa contratual:
  `RIGHT_NOT_ENDABLE` nomeia a cadeia, o vendedor continua titular e o uso segue
  vigente; com a cláusula `TRANSFER` no contrato, o uso encerra pela venda;
- transferência tentando encerrar ocupação: `RESIDENT_ERASED` nomeia a cadeia e
  não altera o estado;
- expulsão pedida por quem não é titular: `EVICTION_NOT_AUTHORIZED`; a expulsão
  pelo titular encerra a ocupação por `EVICTION`; o expulso continua no registro
  com situação não morada, direitos vazios e alternativas de casas com vaga;
- mudança com dependente: convite por uso `DWELLING`, mudança de principal e
  filho, preservação de ids e novas ocupações no destino; destino cheio devolve
  `CAPACITY_EXCEEDED`;
- convite sem título: `TITLE_REQUIRED`; fato repetido: `FACT_EXISTS`; saída
  voluntária; fim de vigência; dois títulos sobrepostos num documento forjado:
  `TITLE_CONFLICT`; notícias em datas de conhecimento diferentes não mudam a
  data de efeito nem a validade; consultas por período, ida e volta por JSON,
  versão desconhecida e campo de apresentação recusados pelo esquema.

O caso reproduzível `scripts/eval/village-housing.ts` lê a fundação de duas
famílias e a abertura [domestic.json](<../../eval/village/housing/domestic.json>)
e observa convite, venda preservando uso, recusa de revogação sem cláusula,
notícias aprendidas depois, expulsão sem e com poder, mudança com dependente,
o registro por período e o fechamento final. Comandos:

```text
npx vitest run --project engine src/village/housing.test.ts src/index.test.ts
npx vitest run --project scripts scripts/eval/village-housing.test.ts
node scripts/eval/village-housing.ts
npm run lint
npm run typecheck
npm run docs:lint
```

Cenários extras estão na seção LAR-05 do
[backlog de testes](<test-backlog.md#lar-05--separar-propriedade-uso-posse-e-moradia>).
Nenhum passo depende de rede, chave, relógio real, arquivo de campanha ou modelo.

## 8. Decisões locais, limites e reversão

- **Estado separado da fundação.** O registro deriva do instante zero e evolui
  por fatos; não altera LAR-01, LAR-02 nem LAR-04. Assim uma casa vendida pode
  ter titular novo sem reescrever a fundação imutável.
- **Título exclusivo e direitos independentes.** Um título ativo por lugar;
  uso, posse e ocupação são direitos próprios. A transferência nunca encerra
  ocupação e só encerra uso ou posse com causa `TRANSFER` contratada.
- **Convite e mudança.** O convite é um `USE` `DWELLING`; a mudança cria
  ocupação. O destino exige título entre os moventes ou convite do principal. O
  dependente é filho direto do principal; a lista de dependentes é explícita e
  ordenada, sem inferência sobre idade ou capacidade.
- **Expulsão.** Exige título ativo do solicitante e causa `EVICTION` no direito
  de ocupação. O expulso continua existindo com situação e alternativas
  observáveis; alternativas são capacidade livre, não ofertas.
- **Custos.** O custo é um inteiro declarado por casa; não executa pagamento,
  não cria dívida, não usa LAR-04 e não muda com o tempo. O pagamento e os
  preços pertencem a ECO-04, ECO-06 e ECO-07/ECO-08.
- **Tempo e conhecimento.** Usa `Instant` e `VillageFactId` de TEM-01 e
  ARQ-01; transições são fatos com ids estáveis; notícias são fatos próprios.
  Não consome sorteios, não ordena por inserção e não lê relógio.
- **Sem herança nem mercado.** Não há leilão, oferta, preço, aluguel pago,
  hipoteca, inventário, transmissão por morte ou câmbio. A partilha de cotas e a
  sucessão patrimonial ficam para ECO-01 e ECO-07/ECO-08.
- **Sem IA e sem I/O.** Nenhuma porta de modelo, arquivo, rede, relógio ou
  aleatoriedade participa das operações ou da conferência.
- **Limites.** A conferência é quadrática nas listas pequenas de direitos; a
  medição de VIL-03 decidirá índices e cópias persistentes. O estado não
  persiste em arquivo, não tem rota no servidor e não liga o registro a
  `VillageAdvanceState` ou ao arquivo de ARQ-01; a ligação com esses contratos
  fica para ARQ-04 e LAR-07.
- **Reversão.** Retirar `housing*.ts`, suas exportações, o caso em `eval/`, os
  testes e a documentação não altera sessões, presets, fundações, livros ou
  campanhas existentes, porque nenhum estado de direitos foi persistido nesta
  etapa. Um estado gravado por versão futura deve ser lido pela sua versão;
  versão desconhecida é recusa tipada.

## 9. Referências

- [Contrato observável da vila](<../architecture/village.md>), §3.2, §3.4, §5 e §8.
- [ADR 0033](<../architecture/adr/0033-village-and-world.md>),
  [ADR 0034](<../architecture/adr/0034-village-civil-time-and-identities.md>),
  [ADR 0037](<../architecture/adr/0037-village-transactions.md>),
  [ADR 0039](<../architecture/adr/0039-village-archive-and-projections.md>),
  [ADR 0040](<../architecture/adr/0040-village-foundation-and-households.md>),
  [ADR 0042](<../architecture/adr/0042-village-visits-and-local-encounters.md>),
  [ADR 0043](<../architecture/adr/0043-village-ledgers.md>) e
  [ADR 0048](<../architecture/adr/0048-village-housing-rights.md>).
- [Fundação da vila](<village-foundation.md>), [visitas da vila](<village-visits.md>),
  [livros da vila](<village-ledgers.md>), [tempo civil](<village-time.md>),
  [transações da vila](<village-transactions.md>) e
  [arquivo da vila](<village-archive.md>).
- [Pesquisa, R10 e R14](<../studies/AI-Fantasy-Pesquisa.md>) e
  [síntese da pesquisa](<../planning/research-findings.md>).
- [Testes e cenários](<test-backlog.md>) e
  [verificação dos direitos](<../evaluation/2026-12-22-lar-05-village-rights.md>).
