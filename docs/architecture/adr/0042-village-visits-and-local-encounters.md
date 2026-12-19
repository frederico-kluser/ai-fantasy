# ADR 0042 — Visitas, presença e encontros locais da vila

- **Status:** Proposto
- **Data:** 2026-12-19
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0033](<0033-village-and-world.md>),
  [ADR 0034](<0034-village-civil-time-and-identities.md>),
  [ADR 0036](<0036-village-schedule.md>),
  [ADR 0039](<0039-village-archive-and-projections.md>),
  [ADR 0040](<0040-village-foundation-and-households.md>), LAR-01, LAR-02,
  R01, R04 e R10,
  [contrato da vila](<../village.md>) §3.4, §5, §6 e §8,
  [visitas da vila](<../../engineering/village-visits.md>)

## Contexto

A fundação de LAR-01 declara quem mora onde, quem pode entrar, o que cada local
oferece e a ocupação ativa apenas no instante zero. Para a vida entre encontros
progredir sem narrador, ainda falta decidir onde cada pessoa está ao longo do
dia, como uma saída altera essa presença, quando uma visita é autorizada e como
um grupo pode se reunir.

Três relações costumam ser confundidas: a lista de entrada de um local, a
presença física de uma pessoa e a atenção de quem participa de um encontro.
Além disso, mudar de lugar não é um teleporte: o trajeto consome um tempo em
que a pessoa não está em lugar nenhum. Um encontro entre várias pessoas exige
um mesmo local e um mesmo horário para o grupo inteiro; cada dupla pode ter um
local comum sem que o trio tenha algum. Por fim, a memória de um encontro não
pode alcançar quem já saiu nem quem apenas estava presente sem prestar atenção.

## Decisão

1. **Agenda individual versionada.** O estado canônico `VillageVisits` tem
   versão 1, `stays`, `moves` e `meetings` em ordem canônica. Uma estadia
   (`AgendaStay`) é a ocupação planejada `[from, until)` de um residente num
   lugar com atividade fechada `WORK`, `VISIT`, `REST` ou `LEISURE`. Os ids dos
   eventos são `VillageFactId` estáveis, únicos entre todas as listas e
   fornecidos pela entrada validada; o estado não recicla nem inventa ids.
2. **Acesso, presença e atenção separados.** `canEnterPlace` continua sendo a
   única autorização de entrada; toda estadia e todo destino de mudança passam
   por ela (`ENTRY_DENIED`). A presença é a união da ocupação inicial da
   fundação com as estadias planejadas, consultada por lugar, por residente ou
   como índice canônico. A atenção é a lista explícita de participantes de um
   encontro; estar presente no mesmo lugar não concede atenção nem memória.
3. **Capacidade em todo instante.** A capacidade do local limita a soma de
   ocupações iniciais e estadias em cada ponto coberto. Uma estadia não pode
   sobrepor outra presença, encontro ou indisponibilidade do mesmo residente
   (`AGENDA_CONFLICT`), e a capacidade excedida devolve `CAPACITY_EXCEEDED` com
   lugar, capacidade e contagem.
4. **Mudança de local como evento lógico.** `MoveEvent` liga a presença de
   origem, que termina em `departAt`, a uma estadia de destino que começa em
   `arriveAt = departAt + unavailableSeconds`. O tempo de indisponibilidade é
   configurável por mudança (inteiro ≥ 0) e a pessoa fica presente em nenhum
   lugar durante `[departAt, arriveAt)`. Origem ausente ou no lugar errado
   devolve `NOT_AT_ORIGIN`; destino sem estadia no instante exato devolve
   `NO_DESTINATION_STAY`; uma estadia dentro do trânsito devolve
   `AGENDA_CONFLICT`.
5. **Interseção comum do grupo.** Um encontro (`MeetingEvent`) é uma camada de
   atenção sobre residentes já presentes: todo residente da atenção precisa
   poder entrar no local e estar presente nele por todo o intervalo. O local
   precisa estar na interseção dos locais autorizados para o grupo; quando não
   há local comum, `NO_COMMON_PLACE` recusa o encontro; quando falta o horário
   comum, `NOT_PRESENT` nomeia o residente ausente. `commonMeetingOptions`
   devolve as janelas comuns de tempo e lugar a partir das mesmas regras.
   Nenhum residente participa de dois encontros sobrepostos
   (`MEETING_CONFLICT`).
6. **Lembranças privadas e perspectivas.** Registrar um encontro consolida no
   arquivo de ARQ-01 um fato `OCCURRENCE` (autoria `ENGINE`, campos `COUNT` e
   `VALUE` com leitores restritos à atenção, ocorrido em `from`, consolidado em
   `until`) e uma cópia privada `DIRECT` para cada residente da atenção, com
   recebimento em `until`. Quem saiu antes não está na atenção e não recebe
   cópia; quem estava presente sem atenção também não. A projeção de ARQ-01
   mantém o fato fora do alcance de quem não é leitor. A gravação é uma
   operação pura de acréscimo; cada encontro deve ser registrado uma vez pelo
   chamador.
7. **Fronteira desta etapa.** Ficam de fora o mercado completo, a sucessão
   patrimonial, os direitos completos de uso de LAR-05, a alocação diária de
   tempo e renda de LAR-06, o encontro de conversa de LAR-03, rotas físicas,
   mapa contínuo, persistência, servidor e narração. O módulo usa só o caso
   doméstico de LAR-01 e não chama modelo, relógio, rede ou sorteio. Os
   encontros usam a ordem canônica dos ids, sem consumir sorteio de TEM-02.

## Consequências

### Positivas

- A história de trabalho, visita, descanso e lazer de cada residente fica
  auditável em listas canônicas, independentes da ordem de inserção.
- A separação entre autorização, presença e atenção evita que entrar num
  lugar, estar perto ou residir conceda participação ou memória.
- O tempo de indisponibilidade é explícito e configurável, e o índice de
  presença mostra o trânsito como ausência em ambos os lados da mudança.
- O grupo só se reúne com um local e um horário comuns; o caso cíclico de
  três residentes é representável sem regra especial.
- A memória de um encontro passa pelo arquivo e pela projeção já existentes,
  preservando a perspectiva de quem estava lá.

### Negativas / custos

- A validação completa do estado é refeita a cada planejamento e percorre as
  listas e a ocupação inicial em O(n²) nos piores casos; a medição de VIL-03
  decidirá índices e cópias persistentes.
- `MoveEvent` exige ligação exata com as estadias de origem e destino, então o
  chamador precisa planejar a estadia de destino antes da mudança.
- O encontro não cria presença: planejar encontros requer planejar antes as
  estadias que colocam o grupo no mesmo lugar.
- Registrar lembranças não é idempotente; repetir a chamada para o mesmo
  encontro duplica o fato no arquivo. O chamador controla cada ocorrência.

### Riscos

- Derivar acesso, presença ou atenção de outro campo futuro quebraria a
  separação; a revisão deve conferir as três relações.
- Se uma regra futura deixar uma pessoa sair durante um encontro ou mudar a
  atenção depois do fato, será preciso novo ADR; o estado versionado atual não
  reescreve o passado.
- A capacidade e a memória ainda não dialogam com direitos de LAR-05 nem com
  estoques de LAR-04; acoplar essas regras sem contrato próprio pode duplicar
  efeitos.

## Alternativas consideradas

- **Uma única lista de presença com a atividade e o encontro no mesmo campo.**
  Rejeitada: confunde quem pode entrar, quem está presente e quem presta
  atenção, e apaga a diferença entre testemunha e participante.
- **Mudança de local sem tempo de indisponibilidade.** Rejeitada: permite
  presença duplicada nos dois lugares ou uma chegada instantânea que ignora o
  trânsito.
- **Encontro escolhido pela interseção de cada dupla.** Rejeitada: o caso de
  três moradores com locais `{casa, praça}`, `{praça, oficina}` e
  `{oficina, casa}` permite cada dupla e não permite o trio.
- **Memória para todos os presentes no lugar.** Rejeitada: quem apenas estava
  no lugar, ou já tinha saído, não prestou atenção nem recebeu a informação.
- **Criar a presença do encontro automaticamente.** Rejeitada nesta etapa:
  duplicaria a ocupação e esconderia a diferença entre estar e participar.

## Critérios de verificação

- Uma visita à porta fechada devolve `ENTRY_DENIED` e não altera o estado.
- Dois compromissos sobrepostos do mesmo residente devolvem `AGENDA_CONFLICT`;
  dois encontros sobrepostos do mesmo residente devolvem `MEETING_CONFLICT`.
- Uma mudança de `departAt` a `arriveAt` deixa o residente ausente durante
  todo o trânsito e presente no destino a partir de `arriveAt`.
- O trio com locais em ciclo não tem lugar comum e devolve `NO_COMMON_PLACE`;
  três presenças escalonadas não têm horário comum e devolvem `NOT_PRESENT`.
- Quem sai da oficina antes de um encontro posterior não recebe cópia nem vê o
  fato na própria projeção; os participantes veem.
- O estado conflui pelo esquema estrito, é determinístico na ordem canônica e
  não usa relógio, rede, sorteio ou modelo.

## Reversão

Reverter o PR remove `visits*.ts`, suas exportações, o caso em
`eval/village/visits/` e a documentação. Nenhum formato persistido desta etapa
foi gravado em campanhas; se uma versão futura existir, a reversão mantém o
leitor da versão e a última revisão íntegra, sem migração destrutiva.
