# Estágios de vida, idade e capacidade funcional da vila

> **VID-01 · 2026-12-19.** Fixa os estágios de vida, a incerteza de nascimento e os
> eventos do calendário de vida do morador. O contrato observável está no
> [contrato da vila](<../architecture/village.md>) §3.2, §3.4, §5 e §7; a decisão
> estrutural é o
> [ADR 0044](<../architecture/adr/0044-village-life-stages-and-functional-capacity.md>).
> O módulo fica em `packages/engine/src/village/life*.ts` e é exportado por
> `@ai-fantasy/engine`. A evidência está no
> [relatório de VID-01](<../evaluation/2026-12-19-vid-01-life-stages.md>) e o caso
> reproduzível em [eval/village/life](<../../eval/village/life/README.md>).

## 1. Escopo e autoridade

A fundação (A1) declara o calendário, o registro de identidades de TEM-01 e a
semente de vida de cada morador. O motor (A3) deriva a posição inicial na
criação e aplica as transições no avanço. Nenhum modelo, relógio, sorteio,
arquivo ou rede participa da criação, do avanço, da consulta ou da validação.

Esta etapa não implementa morte, fertilidade, gestação, doença, lesão,
recuperação, cuidado prestado nem sucessão. Também não define parâmetros
clínicos, diagnóstico, medicamentos ou simulação de órgãos. O estado de vida
guarda apenas capacidade funcional, dependência de cuidados, etapa e o
calendário civil. As taxas estocásticas de mortalidade e de fertilidade
pertencem a VID-05, VID-06 e VID-07; as transições desta etapa são limiares
determinísticos de idade.

A modalidade de conversa e seus arquivos não mudam. A faixa etária de
apresentação de `character/state.ts` continua com o papel que já tinha: não é
lida por regra, não entra no hash e não é migrada. A gravação da campanha e do
estado de vida pertence a ARQ-02 e ARQ-03; o motor não faz I/O.

## 2. Estado canônico versionado

`LIFE_FORMAT_VERSION` é 1 e `LIFE_PROFILE_VERSION` é 1. O documento
`VillageLifeState` tem:

| Campo | Conteúdo |
| --- | --- |
| `formatVersion` | 1. Versão desconhecida é `UNSUPPORTED_LIFE_VERSION`. |
| `profile` | 1, a versão da tabela de passos de idade de §3. |
| `calendar` | `CalendarSet` de TEM-01, com época e tabelas versionadas. A época precisa coincidir com a do registro de identidades na criação. |
| `since` | Instante fechado em que o estado foi criado; ancora a posição inicial e as transições posteriores. |
| `instant` | Último instante fechado; o avanço só cresce. |
| `residents` | Um registro por identidade de TEM-01, na ordem dos ids, que são os índices do arranjo. |

Cada `ResidentLife` guarda:

- **`resident`** — id estável de TEM-01.
- **`birth`** — uma das três formas da tabela abaixo.
- **`position`** — o valor usado nas decisões: `{ step, stage, care, capabilities }`.
  `step` é o índice do passo e a chave estável da transição no morador; `stage`
  é uma etapa fechada; `care` é a dependência de cuidados derivada das
  capacidades e guardada; `capabilities` tem `selfCare`, `mobility`, `work` e
  `cognition` na escala unipolar de 0 a 10.000 pontos-base.
- **`transitions`** — transições já aplicadas, em ordem estritamente crescente
  de `step`. Cada uma guarda `step`, `effectiveAt`, `stage`, `care`,
  `capabilities` e `certainty` (`EXACT` ou `APPROXIMATE`).

| Forma de `birth` | Quando | O que o estado guarda |
| --- | --- | --- |
| `EXACT` | A identidade de TEM-01 tem `bornAt` conhecido. | O instante absoluto, que precisa ser igual a `bornAt`. |
| `APPROXIMATE` | A fundação declara um intervalo explícito e a identidade não tem `bornAt`. | O intervalo inclusivo `{ earliest, latest }` e a imputação `{ method: "MIDPOINT", at }`, gravada uma única vez na criação. |
| `UNKNOWN` | O fundador não tem data nem intervalo. | Apenas `{ certainty: "UNKNOWN" }`; a posição inicial foi declarada explicitamente na semente. |

A imputação `MIDPOINT` é o piso do ponto médio do intervalo:
`earliest + floor((latest - earliest) / 2)`. Ela é calculada na criação, fica
gravada e nunca é recalculada numa retomada. O estado guarda o intervalo e a
imputação, de modo que a data aproximada é reproduzível e identificada pelo
método e pela certeza `APPROXIMATE`. A checagem rejeita um estado cuja imputação
não seja o ponto médio do intervalo ou cujo intervalo não seja seguro e
ordenado.

Nenhum nome, descrição, faixa etária de apresentação, parâmetro clínico ou
órgão entra no documento. O esquema estrito recusa um campo desconhecido, e
`checkVillageLifeState` recalcula a linha do tempo para conferir a posição e
as transições.

## 3. Estágios, cuidado e capacidades por idade

A tabela `LIFE_STEPS` do perfil 1 tem 16 passos ordenados por idade civil
completa. A etapa muda em 1, 13, 18 e 65 anos; os outros passos mudam somente
capacidade funcional ou dependência de cuidados. A capacidade é um inteiro na
escala de pontos-base de `bp`, com 10.000 significando capacidade plena.

| Idade | Etapa | Cuidado | `selfCare` | `mobility` | `work` | `cognition` |
| ---: | --- | --- | ---: | ---: | ---: | ---: |
| 0 | `INFANT` | `FULL` | 0 | 0 | 0 | 1.000 |
| 1 | `CHILD` | `FULL` | 1.500 | 3.500 | 0 | 2.500 |
| 2 | `CHILD` | `PARTIAL` | 3.500 | 6.000 | 0 | 4.500 |
| 6 | `CHILD` | `PARTIAL` | 6.000 | 9.000 | 1.000 | 6.500 |
| 12 | `CHILD` | `PARTIAL` | 7.500 | 10.000 | 2.000 | 7.500 |
| 13 | `ADOLESCENT` | `NONE` | 8.000 | 10.000 | 3.000 | 8.000 |
| 16 | `ADOLESCENT` | `NONE` | 9.000 | 10.000 | 5.000 | 9.000 |
| 18 | `ADULT` | `NONE` | 10.000 | 10.000 | 8.000 | 10.000 |
| 25 | `ADULT` | `NONE` | 10.000 | 10.000 | 10.000 | 10.000 |
| 50 | `ADULT` | `NONE` | 10.000 | 9.800 | 9.500 | 10.000 |
| 65 | `ELDER` | `NONE` | 9.500 | 9.000 | 5.000 | 9.500 |
| 70 | `ELDER` | `NONE` | 9.000 | 8.000 | 2.000 | 9.000 |
| 75 | `ELDER` | `PARTIAL` | 7.500 | 6.500 | 0 | 8.500 |
| 80 | `ELDER` | `PARTIAL` | 5.000 | 4.000 | 0 | 8.000 |
| 85 | `ELDER` | `FULL` | 2.500 | 2.000 | 0 | 7.000 |
| 90 | `ELDER` | `FULL` | 1.000 | 1.000 | 0 | 6.000 |

A dependência de cuidados é derivada e guardada na posição:

- `FULL` quando `selfCare < 3000` ou `mobility < 3000`;
- `PARTIAL` quando não é `FULL` e `selfCare < 8000` ou `mobility < 7000`;
- `NONE` nos demais casos.

`careDependencyOf` expõe essa regra. O estado nunca guarda só as capacidades
para recalcular o cuidado a cada decisão: a posição guarda `care`, `stage` e
`capabilities` juntos. Um morador com nascimento datado recebe a posição do
passo da idade em anos completos no instante de criação (`since`); um fundador
sem data recebe a posição declarada na fundação. As mudanças são graduais nos
passos da tabela, não uma queda única ao entrar na velhice.

## 4. Hipóteses de cenário: origem e limites

Todos os números desta etapa são hipóteses sintéticas de simulação, não
medições clínicas nem calibração histórica. A origem e os limites de cada grupo:

| Grupo | Origem | Limites |
| --- | --- | --- |
| Limiares de etapa (`1`, `13`, `18`, `65` anos) | Hipótese local de cenário para separar infância, adolescência, maturidade e velhice, seguindo a necessidade de idade como causa de [R09](<../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>). | Não calibrado por sexo, região, saúde, nutrição ou mortalidade; mudar um limiar exige nova versão do perfil, nunca reescrever o estado de uma campanha. |
| Passos de capacidade (`0` a `90` anos) e valores em `bp` | Hipótese sintética local para produzir crescimento e declínio graduais e distinguir capacidade funcional de cuidados; os valores são candidatos de calibração. | Sem parâmetro clínico, medida antropométrica, diagnóstico ou órgão; sem variação individual por doença, lesão ou trabalho nesta etapa; degraus discretos, sem decaimento contínuo; não validados por dados externos. |
| Limiares de cuidado (`3000`, `8000`, `7000`) | Regra local que transforma `selfCare` e `mobility` em necessidade cotidiana de cuidado, alinhada à separação de capacidade e cuidado pedida em [R09](<../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>). | Não é instrumento de dependência nem prognóstico; não calcula horas de cuidado, cuidadores disponíveis, demanda nem alocação (VID-02 e VID-03). |
| Imputação `MIDPOINT` | Método determinístico para identificar uma data representativa quando só se conhece o intervalo, conforme a recomendação de registrar intervalo e imputação uma vez em [R09](<../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>). | É um ponto dentro do intervalo, não uma probabilidade nem uma estimativa populacional; a incerteza permanece declarada no intervalo e na certeza `APPROXIMATE`, e todas as transições usam a mesma imputação gravada. |
| Taxas estocásticas de óbito, nascimento e doença | Não existem nesta tarefa. | VID-05, VID-06 e VID-07 registrarão as suas hipóteses por cenário, com origem, exposição, unidade e limites; o saldo demográfico não prova saúde individual (§10 de [village.md](<../architecture/village.md#10-as-20-escolhas-evidência-futura-e-limite>)). |

## 5. Faixa legada e campanhas históricas

`AGE_BANDS`, `AgeBand` e `CharacterIdentity.ageBand` permanecem no módulo de
conversa como apresentação: fora do hash, fora das regras e fora da validação de
vida. Nenhuma semente de vida recebe uma faixa etária, e o esquema estrito
recusa um campo `ageBand` dentro do estado de vida. Alterar nome, descrição,
pronomes ou faixa de apresentação não muda o estado causal nem o hash.

A fundação de uma campanha nova precisa declarar o instante exato, um intervalo
explícito ou a ausência de data. Uma faixa de apresentação legada não fornece
uma data individual retroativa:

- se a identidade de TEM-01 tem `bornAt`, a semente precisa ser `EXACT` com o
  mesmo instante;
- se a identidade não tem `bornAt`, a semente aceita `APPROXIMATE` com intervalo
  explícito ou `UNKNOWN`, mas recusa `EXACT` como data inventada;
- um fundador `UNKNOWN` declara a posição funcional inicial e nunca recebe
  aniversário, idade ou transição derivada de uma faixa.

As campanhas históricas continuam legíveis nos formatos delas, sem migração e
sem reinterpretação da faixa. Uma leitura futura pode apresentar um rótulo a
partir da posição guardada, mas essa apresentação não é escrita de volta no
estado nem lida por regra.

## 6. Aniversário, idade e calendário de vida

A idade é derivada de `ageInYears` de TEM-01 sobre o instante exato ou a
imputação gravada, e `lifeAgeAt` devolve os anos completos com a certeza
`EXACT` ou `APPROXIMATE`. Um fundador `UNKNOWN` devolve ausência de idade
(`null`). Antes do nascimento, o erro de TEM-01 é devolvido como `TIME_ERROR`.

Cada passo posterior ao passo corrente vira uma transição no primeiro segundo
do aniversário observado do ano `ano de nascimento + fromAge`, resolvido por
`birthdayInYear` de TEM-01. Uma data suprimida, uma reforma de calendário e o
ano do nascimento seguem exatamente a regra civil de TEM-01; o estado guarda a
versão do calendário que usou. Os contratos de prazo de TEM-01 não são
redefinidos: uma transição de vida não é um contrato, e VID-01 não cria
obrigações. Cada aniversário e cada contrato continuam com a chave estável e o
processamento único de TEM-01; aqui a chave estável da transição é
`(morador, passo)` e a lista `transitions` é o registro de ocorrências.

`lifeCalendarEvents(state, from, to)` lista os eventos pendentes no intervalo
`(from, to]`, com os dois instantes iguais ou posteriores ao último instante
fechado do estado. O resultado tem eventos `BIRTHDAY` (data, ano, instante,
`suppressed` e certeza) e `TRANSITION` (passo, instante, etapa, cuidado e
capacidades), ordenados por instante, morador, tipo (aniversário antes de
transição) e ano ou passo. Um nascimento `APPROXIMATE` marca os dois eventos
com `APPROXIMATE`; um fundador `UNKNOWN` não produz evento algum.

**Aniversário durante um encontro.** O encontro é lateral ao calendário da vida
e não pausa nem duplica um aniversário (D-11 de [village.md](<../architecture/village.md#22-matriz-das-regras-d-09-a-d-21-por-modalidade>)).
O caso de referência abre uma janela de encontro entre os dias 360 e 370; no dia
365 o morador completa 18 anos. A janela lista o aniversário e a transição para
`ADULT` no mesmo instante; avançar no aniversário grava a transição uma vez, e
avançar no fim do encontro não a repete. A posição `ADULT` já está no estado
para a decisão seguinte, sem esperar o encontro terminar. Ligar encontros e
foco a esses eventos pertence a LAR-02, LAR-03 e às tarefas consumidoras.

## 7. Transição uma vez, estado e retomada

`createVillageLifeState(calendar, identities, seed, at)` recebe o calendário de
TEM-01, o registro de identidades de LAR-01, uma semente com um registro por
identidade e o instante inicial. Valida calendário, identidades, época, cobertura
de residentes, `bornAt`, intervalo e posição explícita antes de declarar o
estado. O estado nasce com `since = instant = at` e sem transições; a posição
inicial já é a idade em `at` ou a posição declarada de um fundador sem data.

`advanceLife(state, to)` exige `to >= instant`, recalcula a linha do tempo na
checagem e acrescenta, para cada morador datado, somente os passos entre a
posição corrente e a idade em `to`. Cada passo entra uma vez, no seu aniversário
observado, e a posição final é a do último passo. Avançar em um salto ou em
vários cortes até o mesmo instante produz o mesmo estado, as mesmas transições e
o mesmo hash. Avançar para o mesmo instante devolve o mesmo estado; voltar no
tempo é `PAST_INSTANT`. Reabrir o estado depois de uma mudança de etapa preserva
a posição e a lista de transições; uma chamada seguinte acrescenta apenas os
passos seguintes, sem duplicar aniversários nem transições.

`checkVillageLifeState` confere o cabeçalho, o calendário, a ordem dos
residentes, o nascimento e a imputação, a posição contra o perfil e a linha do
tempo calculada por TEM-01. Por isso uma transição faltante, repetida, fora do
aniversário ou com a posição trocada é `INVALID_LIFE_STATE`, mesmo que a forma
do JSON pareça válida. `lifePositionOf` devolve a posição guardada para a
decisão; nenhuma regra precisa recalcular etapa ou cuidado a partir da idade ou
de um rótulo.

## 8. Validação externa e erros

`villageLifeStateSchema` valida a forma estrita, incluindo o calendário e a
escala de capacidades. `parseVillageLifeState` sonda a versão, aplica o esquema
e depois `checkVillageLifeState`; não há leitura parcial nem estado publicado
pela metade. Os erros esperados são valores:

| Código | Quando |
| --- | --- |
| `UNSUPPORTED_LIFE_VERSION` | A versão do documento não é 1. |
| `INVALID_LIFE_STATE` | Forma, calendário, residentes, nascimento, imputação, posição ou linha do tempo incoerentes. |
| `INVALID_LIFE_SEED` | Registro de identidades inválido, época divergente ou semente duplicada/inválida. |
| `INVALID_CALENDAR` | O calendário de TEM-01 não passa na checagem. |
| `INVALID_INSTANT` | Instante inválido ou não seguro. |
| `PAST_INSTANT` | Avanço ou pedido de eventos antes do instante fechado do estado. |
| `INVALID_RANGE` | Intervalo de consulta com início depois do fim. |
| `UNKNOWN_RESIDENT` | Id de morador inexistente. |
| `MISSING_RESIDENT` | Identidade sem semente de vida. |
| `INVALID_BIRTH` | Nascimento exato divergente de `bornAt`, data exata para identidade sem `bornAt` ou intervalo inválido. |
| `MISSING_POSITION` | Fundador sem data sem posição explícita. |
| `UNEXPECTED_POSITION` | Nascimento datado com posição declarada. |
| `INVALID_POSITION` | Posição que não corresponde a um passo e ao cuidado derivado. |
| `TIME_ERROR` | Erro tipado de TEM-01, com o `timeError` original. |

O parser e a checagem não fazem I/O e não chamam modelo. A persistência e a
validação do documento completo da campanha continuam em ARQ-02 e ARQ-03.

## 9. Saúde funcional separada da clínica e dos órgãos

Em [VID-05](<village-births.md>), o ingresso após o início da campanha
preserva a data de abertura de toda a coorte. Para o novo morador, a
verificação da linha do tempo inicia no instante de nascimento. O primeiro
passo é `INFANT`. O relógio corrente precisa alcançar o ingresso antes que
a pessoa possa constar do estado.

A posição guarda capacidade funcional (`selfCare`, `mobility`, `work`,
`cognition`) e dependência de cuidados (`NONE`, `PARTIAL`, `FULL`). Não há
pressão, temperatura, diagnóstico, sintoma, medicamento, órgão, exame nem
parâmetro de laboratório no estado. As solicitações de corpo de uma cena não
fornecem taxas anuais, como registra [R09](<../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>).
O [perfil funcional de VID-03](<village-health.md>) combina essa posição com
um diário próprio de episódios, recuperação e apoio prestado. VID-06 e VID-07 tratarão óbito e balanço demográfico
como eventos e regras separados.

## 10. Casos de referência, testes e evidência

Os três casos pedidos pelo prompt têm teste que falha sem a implementação:

| Caso | Entrada sintética | Resultado verificado |
| --- | --- | --- |
| Aniversário durante encontro | Morador com nascimento exato 17 anos antes da época; janela de encontro dos dias 360 a 370; aniversário de 18 anos no dia 365 | A janela lista `BIRTHDAY` e `TRANSITION` para `ADULT` no instante 31.536.000 s; avançar no aniversário e no fim do encontro deixa uma única transição, passo 7. |
| Reabrir após mudança de etapa | Morador nascido no dia 68 do ano 1; avanço até os 13 anos; estado serializado e relido por `parseVillageLifeState`; avanço até os 18 | O estado relido é igual; até os 18 entram apenas os passos 6 e 7 (16 e 18 anos), a posição final é `ADULT` e a transição não se repete. |
| Fundador sem data detalhada | Identidade sem `bornAt`; intervalo explícito cujo ponto médio é um dia de início; fundador `UNKNOWN` com posição `ADULT` declarada; faixa de apresentação fora da semente | O intervalo e uma única imputação `MIDPOINT` ficam gravados; a idade é 40 com `APPROXIMATE`; eventos e transições aproximados são identificados; o fundador `UNKNOWN` não recebe data, idade, aniversário nem transição. |

O caso `eval/village/life` executa os três moradores, compara o avanço contínuo
com cortes, confere a ida e volta canônica por JSON e imprime o hash
`7a302b71ce1e82f0`. Os testes e comandos de reprodução estão registrados no
[relatório de evidência](<../evaluation/2026-12-19-vid-01-life-stages.md>).
Cenários adicionais não automatizados ficam na seção VID-01 do
[backlog de cenários](<test-backlog.md>).

## 11. Decisões locais, limites e reversão

- **Decisões locais.** A posição inicial de um morador datado é a idade em
  `since`; a de um fundador sem data é declarada, não inferida. Um nascimento
  exato não é aceito quando a identidade de TEM-01 não tem `bornAt`, para não
  criar data retroativa. A imputação é o piso do ponto médio, gravado uma vez. A
  dependência de cuidados é derivada de `selfCare` e `mobility` e guardada, em
  vez de recalculada por regra. A tabela de idade é um perfil versionado; mudar
  um valor exige novo perfil, não editar o estado. Eventos de calendário só são
  listados depois do último instante fechado.
- **Limites.** Não há morte, fertilidade, gestação, doença, lesão, cuidado
  prestado, sucessão, mercado, parâmetros clínicos, órgãos, taxas estocásticas,
  persistência de campanha nem integração com a agenda ou com encontros nesta
  etapa. A tabela não é calibração histórica; o caso de 365 dias é um fixture de
  teste. Um fundador sem data fica sem aniversários até uma entrada futura
  registrar um intervalo ou uma data por regra própria.
- **Reversão.** Remover o módulo e a exportação de `@ai-fantasy/engine` não
  altera sessões, campanhas, formatos ou a faixa etária legada, porque nenhum
  dado de campanha foi gravado. Se uma versão futura já tiver estados gravados,
  a reversão mantém o leitor da versão e recusa versão desconhecida; não há
  migração destrutiva.

## 12. Referências

- [Contrato observável da vila](<../architecture/village.md>), §3.2, §3.4, §5 e §7.
- [ADR 0044](<../architecture/adr/0044-village-life-stages-and-functional-capacity.md>).
- [Tempo civil e identidade estável](<village-time.md>) (TEM-01).
- [Fundação da vila](<village-foundation.md>) (LAR-01).
- [ADR 0034](<../architecture/adr/0034-village-civil-time-and-identities.md>).
- [ADR 0040](<../architecture/adr/0040-village-foundation-and-households.md>).
- [Pesquisa, R09](<../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>).
- [Visão da vila](<../planning/village-vision.md>), corpo e idade.
- [Presets, §10](<../architecture/presets.md>), faixa etária de apresentação.
- [Relatório de VID-01](<../evaluation/2026-12-19-vid-01-life-stages.md>) e
  [caso reproduzível](<../../eval/village/life/README.md>).
