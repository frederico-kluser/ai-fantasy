# Visitas, presença e encontros locais da vila

> **LAR-02 · 2026-12-19.** Fixa a agenda individual, o índice de presença, a
> mudança de local com tempo de indisponibilidade e os encontros com atenção
> própria. O contrato observável está no
> [contrato da vila](<../architecture/village.md>) §3.4, §5, §6 e §8; a decisão
> estrutural está no
> [ADR 0042](<../architecture/adr/0042-village-visits-and-local-encounters.md>);
> a fundação é a de [LAR-01](<village-foundation.md>). O módulo fica em
> `packages/engine/src/village/visits*.ts` e é exportado por
> `@ai-fantasy/engine`. O caso reproduzível está em
> [eval/village/visits](<../../eval/village/visits/README.md>), a evidência em
> [verificação das visitas](<../evaluation/2026-12-19-lar-02-village-visits.md>)
> e os demais cenários no
> [backlog de testes](<test-backlog.md#lar-02--simular-saídas-encontros-e-retorno-a-casa>).

## 1. Escopo e autoridade

A agenda da vila planeja **onde cada residente está**, com que atividade e por
quanto tempo, a partir da fundação de LAR-01. Ela não decide regras
econômicas, direitos de moradia, alocação de renda nem conteúdo de conversa:
essas escolhas pertencem a LAR-04, LAR-05, LAR-06 e LAR-03. O recorte é o caso
doméstico necessário aos critérios de LAR-02.

Três relações permanecem separadas em todo o contrato:

| Relação | Fonte | O que decide |
| --- | --- | --- |
| **Autorização de entrada** | `places[].allowed` da fundação, lido por `canEnterPlace` | Se o residente pode entrar no lugar. Conhecer uma oferta, residir ou possuir não autoriza. |
| **Presença** | Ocupação inicial da fundação mais as estadias da agenda | Se o residente está fisicamente num lugar num instante; durante o trânsito está em nenhum. |
| **Atenção** | `attention` explícita de cada encontro | Quem participa do encontro e recebe a lembrança privada. Estar presente no local não concede atenção. |

**Sinal de bloqueio.** Presença duplicada, residente presente em dois lugares
ou informação de um encontro chegando a quem não estava na atenção. **Retomada.**
Recusar o estado inteiro com o erro tipado, repetir o caso afetado e anexar a
evidência da recusa e do estado anterior preservado.

## 2. Estado canônico e versão

`VISITS_FORMAT_VERSION` é 1. O documento `VillageVisits` tem:

| Campo | Conteúdo |
| --- | --- |
| `formatVersion` | 1. Versão desconhecida devolve `UNSUPPORTED_VISITS_VERSION`. |
| `stays` | Estadias planejadas, ordenadas por residente, início, fim e evento. |
| `moves` | Mudanças lógicas, ordenadas por residente, partida, chegada e evento. |
| `meetings` | Encontros, ordenados por início, fim, lugar e evento; `attention` crescente e sem repetição. |

Os ids de evento são `VillageFactId` estáveis, inteiros seguros ≥ 0, únicos
entre as três listas e nunca reciclados por este módulo. Quem os fornece é a
entrada validada (comando tipado); o estado não cria ids nem aceita um id já
usado (`EVENT_EXISTS`). Nomes, descrições e outros dados de apresentação não
entram no documento; o esquema é estrito.

`villageVisitsSchema` valida a forma. `parseVillageVisits(raw, foundation)`
sonda a versão, aplica o esquema estrito e chama `checkVillageVisits`; a
validação semântica precisa da fundação porque confere existência de
residentes e lugares, entrada, capacidade e presença. `checkVillageVisits` não
reordena: uma lista fora da ordem canônica é `INVALID_VISITS`; as operações de
planejamento ordenam uma cópia antes de conferir.

## 3. Agenda individual e índice de presença

Uma estadia (`AgendaStay`) é um intervalo `[from, until)` de um residente num
lugar com atividade `WORK`, `VISIT`, `REST` ou `LEISURE`. `planStay` recusa
intervalo inválido (`INVALID_INTERVAL`), atividade fora do vocabulário
(`INVALID_ACTIVITY`), residente ou lugar desconhecido, entrada negada
(`ENTRY_DENIED`), sobreposição com outra presença, encontro ou trânsito do
mesmo residente (`AGENDA_CONFLICT`) e capacidade excedida em qualquer ponto do
intervalo (`CAPACITY_EXCEEDED`). A capacidade considera a ocupação inicial da
fundação, que termina no seu `until` exclusivo.

O **índice de presença** é a união, em ordem canônica por início, lugar,
residente e fim, da ocupação inicial da fundação com as estadias planejadas.
Consultas:

- `presenceIndex(foundation, visits)` devolve o índice completo;
- `presenceOfResidentAt(foundation, visits, resident, at)` devolve o intervalo
  ativo daquele residente ou `null` quando está ausente ou em trânsito;
- `presentResidentsAtPlace(foundation, visits, place, at)` devolve os
  residentes presentes no lugar, em ordem crescente de id;
- `agendaOfResident`, `movesOfResident` e `meetingsOfResident` devolvem as
  listas individuais aplicáveis.

Um residente tem no máximo um lugar por instante (`AGENDA_CONFLICT`). Estar
presente não exige a permissão de entrada para a ocupação inicial da fundação
(LAR-01), mas toda estadia nova e todo destino de mudança passam por
`canEnterPlace`.

## 4. Mudança de local como evento lógico

`MoveEvent` registra residente, lugar de origem, lugar de destino, `departAt`,
`unavailableSeconds` configurável (inteiro ≥ 0) e
`arriveAt = departAt + unavailableSeconds`. Durante `[departAt, arriveAt)` o
residente está indisponível e presente em nenhum lugar; o índice de presença
não o lista em nenhum lugar nesse intervalo.

Para que a mudança seja uma transição real de presença, a origem e o destino
precisam estar declarados na agenda:

- a presença do residente no lugar de origem precisa estar ativa em
  `departAt - 1` e terminar exatamente em `departAt` (`NOT_AT_ORIGIN`);
- uma estadia no lugar de destino precisa começar exatamente em `arriveAt`
  (`NO_DESTINATION_STAY`);
- nenhuma estadia do residente pode cair dentro de `[departAt, arriveAt)`
  (`AGENDA_CONFLICT`).

Dois deslocamentos do mesmo residente com duração positiva não podem
sobrepor seus períodos de trânsito, mesmo com fatos diferentes
(`AGENDA_CONFLICT`). Assim a [rotina diária](<village-routines.md>) conta
cada segundo uma única vez.

O lugar de origem pode ser a ocupação inicial da fundação que termina em
`departAt`; o destino sempre exige uma estadia planejada. `planMove` recebe o
pedido de mudança e a data de partida; o instante de chegada é derivado e
validado como inteiro seguro. A mudança que não altera o lugar é
`INVALID_MOVE`. `unavailableSeconds` zero é aceito e representa uma transição
instantânea, sem presença duplicada.

## 5. Encontros, atenção e interseção comum

Um encontro (`MeetingEvent`) tem evento, lugar, intervalo `[from, until)` e uma
lista explícita `attention`, não vazia, ordenada e sem repetição. As regras de
`planMeeting` são:

1. o lugar e todos os residentes da atenção precisam existir;
2. o lugar precisa estar na interseção dos lugares autorizados para todo o
   grupo; se o grupo não tem lugar comum, o erro é `NO_COMMON_PLACE`;
3. todo residente da atenção precisa estar continuamente presente no lugar
   durante todo o intervalo; intervalos adjacentes no mesmo lugar são unidos,
   e um residente ausente ou em trânsito devolve `NOT_PRESENT` com o primeiro
   id crescente que falta;
4. nenhum residente pode participar de outro encontro com sobreposição
   (`MEETING_CONFLICT`).

O encontro não cria presença nem capacidade: é uma camada de atenção sobre
residentes que já estão no lugar. Por isso o chamador planeja as estadias antes
dos encontros. `commonMeetingOptions(foundation, visits, residents, window?)`
calcula, para o grupo inteiro, os lugares em que todos podem entrar e os
intervalos em que todos estão presentes ao mesmo tempo, recortados pela janela
opcional (sem janela, o horizonte começa no instante zero). O caso de três
residentes com locais possíveis `{casa, praça}`, `{praça, oficina}` e
`{oficina, casa}` tem opção para cada dupla e nenhuma para o trio.

**Presença não é atenção.** Um residente presente no lugar durante o encontro
mas fora de `attention` não participa e não recebe lembrança. A atenção de um
único residente é aceita como observação individual; o que define a
participação é a lista explícita, não o número de presentes.

## 6. Lembranças privadas dos encontros

`recordMeetingMemories(archive, foundation, visits, meetingId)` transforma um
encontro validado em memória privada usando o arquivo de ARQ-01:

- consolida um fato `OCCURRENCE` com autoria `ENGINE`, participantes iguais à
  atenção, ocorrência em `from`, consolidação em `until`, sem causas e com dois
  campos `DIRECT_HISTORY`: `COUNT` = tamanho da atenção e `VALUE` = id do
  lugar; os leitores de ambos os campos são apenas os residentes da atenção;
- cria, para cada residente da atenção em ordem crescente, uma cópia privada
  `DIRECT` com percepção em `from`, recebimento em `until`, versão alegada 1 e
  origem `DIRECT_HISTORY`;
- devolve o arquivo novo, o fato e as cópias, sem alterar o arquivo de entrada.

Quem saiu antes do encontro não está na atenção e não recebe cópia; quem apenas
estava presente também não. A projeção de ARQ-01 (`projectVillageArchive`)
mantém o fato e suas cópias fora da leitura de quem não é leitor. Um encontro
desconhecido devolve `UNKNOWN_MEETING`; um estado ou arquivo inválido devolve o
erro tipado correspondente (`INVALID_ARCHIVE`, `ARCHIVE_ERROR`). A chamada é
um acréscimo puro: registrar o mesmo encontro duas vezes duplica o fato, e o
chamador é responsável por processar cada encontro uma única vez.

## 7. Operações públicas e erros

| Operação | Resultado |
| --- | --- |
| `emptyVillageVisits()` | Estado vazio com versão 1. |
| `checkVillageVisits(foundation, visits)` | Estado conferido ou `VisitsError`. |
| `parseVillageVisits(raw, foundation)` | Estado externo validado ou `VisitsError`. |
| `planStay(foundation, visits, request)` | `{ visits, stay }` ou erro; a entrada fica intacta na recusa. |
| `planMove(foundation, visits, request)` | `{ visits, move }` ou erro; `arriveAt` derivado. |
| `planMeeting(foundation, visits, request)` | `{ visits, meeting }` ou erro. |
| `presenceIndex`, `presenceOfResidentAt`, `presentResidentsAtPlace` | Leituras da presença. |
| `agendaOfResident`, `movesOfResident`, `meetingsOfResident` | Listas individuais. |
| `commonMeetingOptions(foundation, visits, residents, window?)` | Janelas comuns de lugar e horário. |
| `recordMeetingMemories(archive, foundation, visits, meetingId)` | `{ archive, fact, news }` ou erro. |

Erros esperados são valores `VisitsError`, com `code` e os campos aplicáveis
(`field`, `eventId`, `conflictingEvent`, `resident`, `place`, `from`, `until`,
`departAt`, `arriveAt`, `capacity`, `count` e `archiveError`):
`UNSUPPORTED_VISITS_VERSION`, `INVALID_VISITS`, `INVALID_FOUNDATION`,
`INVALID_ARCHIVE`, `UNKNOWN_RESIDENT`, `UNKNOWN_PLACE`, `UNKNOWN_MEETING`,
`INVALID_EVENT_ID`, `EVENT_EXISTS`, `INVALID_INTERVAL`, `INVALID_ACTIVITY`,
`INVALID_STAY`, `INVALID_MOVE`, `INVALID_MEETING`, `ENTRY_DENIED`,
`AGENDA_CONFLICT`, `CAPACITY_EXCEEDED`, `NO_COMMON_PLACE`, `NOT_PRESENT`,
`NOT_AT_ORIGIN`, `NO_DESTINATION_STAY`, `MEETING_CONFLICT` e `ARCHIVE_ERROR`.

## 8. Casos de referência, testes e reprodução

Os testes de `packages/engine/src/village/visits.test.ts` cobrem:

- visita com a porta fechada: o residente 5 conhece a oferta da oficina, não
  tem entrada e recebe `ENTRY_DENIED` sem alterar o estado;
- visita autorizada do residente 3 à casa 0, com agenda individual e presença;
- dois compromissos coincidentes do residente 0: a segunda estadia recebe
  `AGENDA_CONFLICT` e a primeira permanece;
- saída da oficina antes do segredo: o residente 0 sai às 30.000 s com 600 s
  de indisponibilidade, chega em casa às 30.600 s e não recebe o fato das
  31.000 s, que só aparece na projeção de 4 e 5;
- presença sem atenção: o residente 2 está na praça, mas não recebe memória do
  encontro entre 0 e 1;
- dois encontros sobrepostos do residente 0: o segundo recebe
  `MEETING_CONFLICT`;
- ciclo de locais: cada dupla tem seu lugar comum, o trio não tem e recebe
  `NO_COMMON_PLACE`;
- horários escalonados: o trio não tem interseção de horário e recebe
  `NOT_PRESENT`; a dupla continua válida;
- capacidade futura: a segunda estadia numa praça de capacidade 1 recebe
  `CAPACITY_EXCEEDED`;
- determinismo: ordens opostas de planejamento produzem o mesmo estado, o
  mesmo índice de presença e o mesmo JSON;
- ida e volta por JSON, versão desconhecida e campo de apresentação recusado
  pelo esquema.

O caso reproduzível `scripts/eval/village-visits.ts` lê a fundação de duas
famílias e observa os três casos do prompt, o ciclo de lugares, os horários
escalonados e o determinismo. Comandos:

```text
npx vitest run --project engine src/village/visits.test.ts src/index.test.ts
npx vitest run --project scripts scripts/eval/village-visits.test.ts
node scripts/eval/village-visits.ts
npm run lint
npm run typecheck
npm run docs:lint
```

Cenários extras estão na seção LAR-02 do
[backlog de testes](<test-backlog.md#lar-02--simular-saídas-encontros-e-retorno-a-casa>).

## 9. Decisões locais, limites e reversão

- **Decisões locais.** O id de evento é fornecido pela entrada e apenas
  validado como único; `MoveEvent` exige origem terminando em `departAt` e
  destino começando em `arriveAt`; `unavailableSeconds` zero é aceito; o
  encontro é só atenção sobre presença existente; a atenção não vazia pode ter
  um residente; a capacidade e a entrada são conferidas em todo o intervalo;
  `recordMeetingMemories` grava um fato `OCCURRENCE` com `COUNT` e `VALUE` e
  não é idempotente; nenhum sorteio é consumido (ordem estável por ids).
- **Limites.** Não entram mercado, preços, crédito, herança, sucessão,
  direitos completos de uso, alocação diária de tempo e renda, adaptação de
  cenas de conversa, rotas ou mapa contínuo. O estado não persiste em arquivo,
  não tem rota no servidor e não substitui `VillageAdvanceState` de TEM-05 nem
  a agenda lógica de TEM-03; a ligação com esses contratos fica para LAR-03 e
  LAR-06. A validação completa é O(n²) sobre presenças e encontros; a medição
  de VIL-03 decidirá índices e cópias persistentes. A memória não esquece, não
  se propaga por cópias e não é reaplicada de forma idempotente.
- **Reversão.** Retirar `visits*.ts`, suas exportações, o caso em `eval/`, os
  testes e a documentação não altera sessões, presets, calendários,
  campanhas ou transações existentes, porque nenhum estado de visitas foi
  persistido nesta etapa. Se uma versão futura gravar estados, a reversão
  mantém o leitor da versão e a última revisão íntegra, sem migração
  destrutiva.

## 10. Referências

- [Contrato observável da vila](<../architecture/village.md>), §3.4, §5, §6 e §8.
- [ADR 0033](<../architecture/adr/0033-village-and-world.md>),
  [ADR 0034](<../architecture/adr/0034-village-civil-time-and-identities.md>),
  [ADR 0036](<../architecture/adr/0036-village-schedule.md>),
  [ADR 0039](<../architecture/adr/0039-village-archive-and-projections.md>) e
  [ADR 0040](<../architecture/adr/0040-village-foundation-and-households.md>).
- [Fundação da vila](<village-foundation.md>), [agenda lógica](<village-schedule.md>)
  e [arquivo da vila](<village-archive.md>).
- [Pesquisa, R01, R04 e R10](<../studies/AI-Fantasy-Pesquisa.md>) e
  [síntese da pesquisa](<../planning/research-findings.md>).
- [Testes e cenários](<test-backlog.md>) e
  [verificação das visitas](<../evaluation/2026-12-19-lar-02-village-visits.md>).
