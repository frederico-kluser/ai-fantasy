# Encontros locais embutidos no tempo da vila

> **LAR-03 · 2026-12-19.** Fixa o adaptador puro que embute uma cena de conversa
> no calendário da vila e o contrato de projeção de participantes. O contrato
> observável está no [contrato da vila](<../architecture/village.md>) §3.4 e
> §6; a decisão estrutural está no
> [ADR 0046](<../architecture/adr/0046-village-local-encounters.md>). A
> fundação é a de [LAR-01](<village-foundation.md>), as visitas são as de
> [LAR-02](<village-visits.md>) e os fatos e projeções são os de
> [ARQ-01](<village-archive.md>). O módulo fica em
> `packages/engine/src/village/encounter*.ts` e é exportado por
> `@ai-fantasy/engine`. O caso reproduzível está em
> [eval/village/encounters](<../../eval/village/encounters/README.md>), a
> evidência em
> [verificação dos encontros](<../evaluation/2026-12-19-lar-03-village-encounters.md>)
> e os demais cenários no
> [backlog de testes](<test-backlog.md#lar-03--conectar-o-motor-de-conversas-ao-calendário>).

## 1. Escopo e autoridade

O encontro local adapta o elenco pequeno da conversa (até oito personagens) a
uma reunião da vila e executa a cena em segundos inteiros do calendário. O
motor de conversa continua sendo a autoridade dos atos, silêncios, saídas,
consequências e sorteios da cena; a vila continua sendo a autoridade do
calendário, da agenda, dos locais, do acesso e das atenções. O adaptador só
desloca o passo para uma linha do tempo auditável:

- a decisão (passo 5 da cena) é emitida no instante absoluto do encontro;
- os ticks de cinco segundos ficam pendentes e são executados um a um;
- eventos externos são intercalados nos seus próprios instantes;
- uma urgência cancela os ticks não realizados e guarda o resto corporal.

Não entram nesta etapa o mercado completo, a sucessão patrimonial, o direito
completo de moradia, a alocação diária de tempo e renda, a narração, as rotas
físicas e o mapa contínuo. A cobrança externa é registrada como fato temporal;
o saldo e a mora pertencem a LAR-04 e LAR-05.

## 2. Projeção de participantes e grupos

`ENCOUNTER_PROJECTION_VERSION` é 1. A projeção de um encontro num instante `at`
é `EncounterProjection`:

| Campo | Conteúdo |
| --- | --- |
| `formatVersion` | 1. |
| `meetingId`, `place`, `at` | O encontro, o lugar e o instante projetado. |
| `groups.attention` | A atenção explícita do encontro, ordenada e nunca truncada. |
| `groups.present` | Residentes presentes no lugar em `at`, em ordem de id. |
| `groups.cast` | Os primeiros oito residentes da atenção, em ordem de id. |
| `groups.castOverflow` | Residentes da atenção além do limite de elenco. |
| `groups.observers` | Presentes fora da atenção: visíveis, nunca ouvintes. |
| `groups.allowed` | Residentes autorizados a entrar no lugar. |
| `policy` | Limite, ordem, atenção, transbordo, observadores e ouvintes. |

A política é constante e visível: `castLimit` igual a 8, `castOrder` residente
crescente, `attention` igual à atenção do encontro, `overflow` mantido na
agenda, `observers` apenas visíveis e `listeners` congelados na emissão. Nenhum
morador é descartado: o nono residente continua na vila, na sua agenda e na
atenção; pode participar de outro encontro no mesmo intervalo porque não
pertence à atenção do primeiro. A presença não concede atenção, e a atenção não
concede entrada: `groups.allowed` é a lista de acesso lida da fundação.

`projectEncounterParticipants(foundation, visits, request)` valida as visitas
inteiras (`checkVillageVisits`) e recusa um encontro desconhecido
(`UNKNOWN_MEETING`), um instante fora do intervalo (`OUTSIDE_MEETING`) ou um
instante inválido (`INVALID_PROJECTION`). Uma falha das visitas é
`VISITS_ERROR` com o erro de LAR-02 em `visits`. `encounterResidentOf` e
`encounterCharacterOf` ligam o personagem `i` da cena ao residente `cast[i]`.

## 3. Ligação à cena local

`openEncounter` recebe a fundação, as visitas, o encontro, o instante, a cena
legada e, opcionalmente, um arquivo. A cena precisa ter exatamente o tamanho
do elenco projetado, com personagens de ids `0..n-1` em ordem crescente, no
tick 0, sem jogador aguardado e sem fim. O personagem `i` corresponde a
`cast[i]`. A fundação, as visitas e o arquivo não são alterados; o arquivo é
conferido por `checkVillageArchive`. O elenco `offstage` da cena conserva seus
vínculos e seu estado congelado.

O lugar da projeção é o lugar funcional da vila. A grade continua sendo apenas
a projeção local do encontro; o lugar não ganha rotas nem mapa contínuo.

## 4. Continuação serializável

`ENCOUNTER_FORMAT_VERSION` é 1. `EncounterState` tem:

| Campo | Conteúdo |
| --- | --- |
| `formatVersion` | 1. Versão desconhecida devolve `UNSUPPORTED_ENCOUNTER_VERSION`. |
| `projection` | A projeção congelada na abertura. |
| `scene` | O estado legado da cena, com o rng já fechado na decisão. |
| `archive` | O arquivo canônico de ARQ-01 com os fatos temporais e as cópias. |
| `instant` | Instante absoluto do último ponto fechado. |
| `nextInstant` | Instante absoluto do próximo ponto de decisão após os ticks pendentes. |
| `decided` | O comando decidido: ato ou silêncio, autor, rótulo, fato, `ticks`, `executedTicks`, ouvintes da emissão, ritmo e mentira. |
| `pending` | Ticks pendentes e `bodySeconds`, o resto corporal em segundos. |
| `facts` | Fatos temporais em ordem de ocorrência. |
| `applied` | Eventos externos já aplicados, ordenados por instante e id. |

`nextInstant` é `instant + pending.ticks × 5` por invariante. A continuidade é
dados imutáveis e serializáveis; `checkEncounter` confere a versão, o sinal
dos intervalos e essa igualdade. O estado do jogador aguardado permanece em
`scene.awaiting`, e `awaitingOfEncounter` o expõe sem duplicar a autoridade.

## 5. Decisão, ouvintes e fatos temporais

`decideEncounter(encounter, input?)` chama a metade de decisão do passo legado
(`beginStep`): aplica a entrada, resolve saídas, vez, silêncio, ato, escuta,
consequências, obrigações, fatos e tendências, e **não** executa ticks. A
semântica é emitida no instante atual, como no passo antigo; diferir o
significado para o fim seria uma regra nova.

- **Ato.** Um `ActResolved` vira `EncounterActFact` com o rótulo real, o fato
  legado, `ticks` planejados, o autor e os ouvintes da emissão. Cada ouvinte
  guarda personagem, residente e perspectiva (`DIRECT`, `FRAGMENT` ou `SEEN`).
  Os ouvintes são congelados nesse instante; quem entra depois não os altera.
- **Silêncio.** Um `Silence` vira `EncounterSilenceFact` com o contador de
  silêncio e um tick pendente; o comando decidido é `SILENCE`.
- **Espera do jogador.** Em `MANUAL`, `decideEncounter` só muda o estado para
  aguardar e devolve os sorteios da decisão; nenhum fato é emitido.
- **Archive.** Os fatos do ato entram no arquivo de ARQ-01 com `SPEECH` ou
  `OCCURRENCE`, `occurredAt` e `consolidatedAt` na emissão, participantes e
  leitores iguais ao autor e aos ouvintes, e campos `AMOUNT` (ticks), `COUNT`
  (ouvintes), `FLAG` (fala), `TERM` (índice estável do ato) e `VALUE` (lugar).
  Cada participante recebe uma cópia privada com a sua perspectiva; o autor
  recebe uma cópia `DIRECT`. O silêncio consolida um `OBSERVATION` com a
  atenção inteira como leitores.

O arquivo interno de LAR-03 mantém esses campos e os recibos originais.
Ao ler uma fala, a projeção de [ARQ-01](<village-archive.md>) aplica
o limite da percepção inclusive em campanhas já gravadas. Ver o autor
permite ler a contagem. Ouvir um fragmento também permite reconhecer
o sinal de fala. O tipo do ato e a duração em ticks ficam fora dessas
leituras. O complemento de [DIL-01](<village-exchanges.md>) guarda
quantidades e prazos separadamente do campo `AMOUNT` legado.

`STEP_ERROR` carrega o código recusado pelo passo legado; `ALREADY_DECIDED`
recusa uma nova decisão enquanto há ticks pendentes; a entrada externa passa
por `engineInputSchema` e um formato inválido é `INVALID_INPUT`.

## 6. Ticks, eventos externos e interrupção

`advanceEncounter(encounter, request?)` executa os ticks pendentes. Cada tick
abre o sorteio no tick legado do estado e ocupa cinco segundos. Um evento
externo (`EncounterExternalEvent`) é uma entrada fixada (A2) com id estável e
instante:

| Evento | Efeito |
| --- | --- |
| `ARRIVAL` | Registra a entrada do residente no lugar; não altera ouvintes anteriores nem o elenco. |
| `CHARGE` | Registra a cobrança doméstica no instante; não altera saldo nem a cena. |
| `URGENCY` | Interrompe a ocupação: cancela o tick corrente e os futuros e guarda o resto corporal. |

Os eventos são ordenados por `(instant, eventId)`; repetir o mesmo id com o
mesmo conteúdo é ignorado, repetir com outro conteúdo é `EVENT_CONFLICT`, e um
evento novo anterior a `instant` é `PAST_EVENT`. Cada evento aplicado entra uma
única vez em `applied` e nos fatos temporais; ele também vira um fato do
arquivo (`OCCURRENCE` ou `PAYMENT`) com os grupos indicados abaixo.

- **Antes do tick.** Eventos com instante no intervalo `[início, fim)` do tick
  são aplicados antes de ele ser executado. Um `ARRIVAL` ou `CHARGE` não
  interrompe: o tick continua e cobre os cinco segundos inteiros.
- **Urgência.** Se o evento é `URGENCY`, o tick corrente não é executado. Os
  ticks restantes são cancelados, `executedTicks` recebe só os já realizados,
  `pending.ticks` fica zero e `bodySeconds` recebe `instant do evento − início
  do tick`. Eventos no mesmo instante da urgência ainda são aplicados uma vez;
  os de instantes posteriores ficam em `remaining`. O resultado é
  `INTERRUPTED` com `eventId`, `at`, `executedTicks`, `cancelledTicks`,
  `bodySeconds` e `ended`.
- **Sem urgência.** Ao fim de todos os ticks, o resultado é `COMPLETED` com
  `ended`. A cena então recebe o fechamento legado (`SceneEnded` quando a
  fatia termina). Com `pending.ticks` zero, `advanceEncounter` devolve `IDLE`,
  `WAITING` ou `ENDED` e deixa os eventos frescos em `remaining`.

**Fala de 15 s interrompida aos 7 s.** Três ticks custam 15 s. O primeiro tick
(0–5 s) é executado; a urgência em 7 s chega no segundo tick (5–10 s). O
segundo e o terceiro ticks são cancelados, o resultado tem `executedTicks = 1`,
`cancelledTicks = 2` e `bodySeconds = 2`; a semântica emitida em 0 s, o rótulo e
os ouvintes da emissão permanecem. O estado da cena é o estado legado depois do
primeiro tick, e o resto de 2 s não é aplicado a um tick parcial nesta etapa: ele
fica no acumulador corporal para a regra que o consumir.

**Uma única autoridade.** O adaptador não soma segundos por outro caminho: cada
tick incrementa `executedTicks` e `instant` em 5 s; a interrupção acrescenta ao
corpo apenas os segundos decorridos do tick cancelado; o tick encerrado não é
repetido. O arquivo recebe cada fato uma vez por evento ou emissão.

## 7. Saídas, fatos temporais e preservação

Um `CharacterLeft` de um tick vira `EncounterExitFact` com o personagem, o
residente, o instante inicial do tick e o tick legado, e consolida uma
`OCCURRENCE` no arquivo com o residente e a atenção como leitores. O silêncio
consolida um `OBSERVATION` com a atenção. Os eventos externos consolidam:

- `ARRIVAL`: `OCCURRENCE` com o residente e a atenção;
- `URGENCY`: `OCCURRENCE` com a atenção, registrando em `AMOUNT`, `COUNT` e
  `TERM` os ticks executados, os cancelados e o resto corporal;
- `CHARGE`: `PAYMENT` privado do residente, com `AMOUNT` e `TERM` (o id do
  evento) e sem crédito ou débito nesta etapa.

Ato, silêncio, saída e evento externo são fatos temporais distintos. Quem não
participou do encontro não entra em `listeners`, leitores ou destinatários de
cópia: a ausência na vila, a presença sem atenção e a chegada posterior nunca
criam ouvinte retroativo. O `offstage` da cena e a fundação e as visitas do
chamador ficam iguais.

## 8. Paridade com o passo antigo

Sem evento externo, `decideEncounter` seguido de `advanceEncounter` produz os
mesmos eventos, os mesmos sorteios e o mesmo estado da cena que `step`, na
mesma sequência de decisões. A decisão fecha o seu drawer e o primeiro tick abre
o próximo com o rng devolvido: os registros de sorteio continuam com os mesmos
`seq`, `tick`, fluxo e resultado. O adaptador usa o mesmo `beginStep`,
`advanceTick` e `finishStep` do motor de conversa, sem regra paralela de ato,
silêncio, saída ou fim de fatia.

## 9. Prazo externo e cena paralela

A duração local da cena nunca é somada ao relógio da vila e o encontro não
pausa a agenda, os direitos nem os demais encontros. O instante absoluto de
cada evento externo é o da vila; uma urgência em 7 s interrompe o encontro em
7 s, e um vencimento em 7 s continua sendo processado nesse instante pela
agenda e pelo avanço de TEM-04 e TEM-05, uma vez só. Uma cobrança simultânea
à urgência é registrada no mesmo instante, mesmo depois de os ticks do ato
serem cancelados. Dois encontros em lugares diferentes têm continuações,
ticks e arquivos próprios; o avanço de um não altera o outro.

## 10. Operações públicas e erros

| Operação | Resultado |
| --- | --- |
| `projectEncounterParticipants(foundation, visits, request)` | `EncounterProjection` ou erro. |
| `encounterResidentOf(projection, character)`, `encounterCharacterOf(projection, resident)` | Ligação elenco × residente ou `null`. |
| `openEncounter(input)` | `EncounterState` no instante pedido ou erro. |
| `decideEncounter(encounter, input?)` | Estado com comando decidido, ouvintes da emissão, ticks pendentes e próximo instante, mais eventos e sorteios da decisão. |
| `advanceEncounter(encounter, request?)` | Estado avançado, eventos e sorteios dos ticks, resultado e eventos restantes. |
| `checkEncounter(encounter)` | Estado conferido ou `INVALID_ENCOUNTER`. |
| `awaitingOfEncounter(encounter)` | Jogador aguardado ou `null`. |
| `parseEncounterExternalEvents(raw)` | Lista validada de eventos externos ou `INVALID_EVENT`. |
| `recordEncounterAct`, `recordEncounterSilence`, `recordEncounterExit`, `recordEncounterExternal` | Consolidação de um fato temporal no arquivo de ARQ-01. |

Os erros esperados são valores `EncounterError`, com `code` e os campos
aplicáveis (`field`, `meetingId`, `instant`, `eventId`, `resident`,
`character`, `visits`, `archive` e `step`): `UNSUPPORTED_ENCOUNTER_VERSION`,
`INVALID_ENCOUNTER`, `INVALID_PROJECTION`, `VISITS_ERROR`, `UNKNOWN_MEETING`,
`OUTSIDE_MEETING`, `INVALID_CAST`, `INVALID_EVENT`, `INVALID_INPUT`,
`PAST_EVENT`, `EVENT_CONFLICT`, `ALREADY_DECIDED`, `STEP_ERROR` e
`ARCHIVE_ERROR`. `ENCOUNTER_EXTERNAL_KINDS` e `ENCOUNTER_ERROR_CODES` são as
listas fechadas; `ENCOUNTER_FORMAT_VERSION`, `ENCOUNTER_PROJECTION_VERSION`,
`ENCOUNTER_CAST_LIMIT` e `ENCOUNTER_PROJECTION_POLICY_INPUT` fixam o contrato.

## 11. Casos de referência, testes e reprodução

Os testes de `packages/engine/src/village/encounter.test.ts` cobrem:

- a projeção de nove presentes, com o nono como observador visível e a agenda
  mantida, e a atenção de nove com o nono no transbordo visível e em outro
  encontro;
- a recusa de encontro desconhecido e de instante fora do intervalo;
- a abertura com elenco divergente e a abertura válida com intervalo vazio;
- o sussurro antes da entrada do terceiro: ouvintes congelados, fato temporal
  da chegada, projeção do entrante sem o ato anterior e do ouvinte com ele;
- a fala de 15 s interrompida aos 7 s: primeiro tick executado, dois cancelados,
  resto corporal de 2 s, estado igual ao legado depois de um tick e semântica
  preservada;
- a chegada aos 6 s, a urgência e a cobrança aos 7 s aplicadas uma vez, com
  repetição ociosa e o prazo mantido;
- a paridade de eventos, sorteios e estado com `step` sem evento externo;
- o silêncio como um tick pendente e fato temporal, e a saída como fato
  temporal com o residente;
- a preservação do `offstage` e da fundação e das visitas;
- o conflito de evento, o evento passado, a entrada inválida, a continuação de
  versão desconhecida e a conferência do estado.

O caso reproduzível `scripts/eval/village-encounters.ts` lê a fundação de duas
famílias, cria a cena local pelos presets padrão e observa os casos do prompt,
a paridade legada e o vencimento da vila em 25.207 s. Comandos:

```text
npx vitest run --project engine src/village/encounter.test.ts src/index.test.ts
npx vitest run --project scripts scripts/eval/village-encounters.test.ts
node scripts/eval/village-encounters.ts
npm run lint
npm run typecheck
npm run docs:lint
```

Cenários extras estão na seção LAR-03 do
[backlog de testes](<test-backlog.md#lar-03--conectar-o-motor-de-conversas-ao-calendário>).

## 12. Decisões locais, limites e reversão

- **Decisões locais.** A decisão e os ticks são separados pela metade de
  decisão do passo legado, reutilizada por `step`; o primeiro tick abre o seu
  drawer com o rng devolvido pela decisão. O elenco é o primeiro oito da
  atenção em ordem de residente; o excedente e os presentes sem atenção ficam
  nos grupos visíveis. O leitor do arquivo é o autor mais os ouvintes da
  emissão; a entrada posterior não ganha leitura. A urgência mantém os eventos
  do mesmo instante e devolve os posteriores em `remaining`. O resto corporal
  é guardado sem tick parcial novo. A paridade sem eventos externos é exata.
- **Limites.** O adaptador não implementa saldo, mora, herança, direitos de
  moradia, narração, caminhos contínuos, relógio de parede, IA, sorteio
  endereçado nem persistência. O relógio interno da cena legada continua
  contando ticks de 5 s; o instante absoluto e os eventos externos usam o tempo
  da vila, e o resto corporal não desloca o relógio da grade. A cena é uma
  fatia local, não a campanha persistente; a ligação com arquivos, ramos e
  outros encontros fica para ARQ-03, ARQ-04 e LAR-07. A validação completa do
  arquivo e das visitas pode custar O(n²) nos piores casos.
- **Reversão.** Retirar `encounter*.ts`, suas exportações, o caso em `eval/`,
  os testes e a documentação não altera sessões, presets, calendários,
  campanhas ou transações existentes, porque nenhum estado de encontro foi
  persistido nesta etapa. Se uma versão futura gravar continuações, a reversão
  mantém o leitor da versão e a última revisão íntegra, sem migração
  destrutiva.
