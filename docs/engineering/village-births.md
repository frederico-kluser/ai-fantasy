# VID-05 · Gestação, nascimentos e cuidado

O perfil 1 aplica hipóteses sintéticas a personagens da campanha. Uma
oportunidade individual do plano tem um fato permanente. Quando há um caso,
a pessoa e esse fato o identificam em todas as residências. O relógio usa
segundos inteiros desde a época da campanha.

## Hipóteses definidas antes da coleta

| Elemento | Regra do perfil 1 | Origem e limite |
| --- | --- | --- |
| Elegibilidade | Estágio `ADULT` de VID-01, pessoa viva e sem outro caso em curso | Controle de elegibilidade do jogo por estágio, sem atributos clínicos |
| Início espontâneo | 5.000 pontos-base por oportunidade em `STEADY`, 2.500 em `STRAINED` | Contraste sintético de dois contextos. Não representa taxa anual. |
| Desfecho com nascimento | 9.000 pontos-base por caso iniciado em `STEADY`, 7.500 em `STRAINED` | Hipótese de contraste com alternativa explícita sem nascimento |
| Relógio | Mudança de demanda aos 120 dias, desfecho aos 240 dias | Dois blocos iguais que permitem observar a mudança e o nascimento no ano de R09. Duração fictícia. |
| Demanda diária | 40 minutos na primeira etapa e 80 na segunda. Após o nascimento, usar a posição de VID-01 e a tabela de VID-03. | Valores sintéticos de dependência parcial e integral do perfil funcional. Atribuição de responsabilidade não prova atendimento. |
| Ordenação em empate | Perda de responsável, mudança, desfecho, mudança de etapa, abertura. Em cada grupo ordenar pelo fato. | O cuidador ausente não assume outro vínculo e o endereço válido no desfecho determina o lar. |

O modo `DIRECTED` fixa `BIRTH` ou `NO_BIRTH` para casos de controle
e preserva as condições de elegibilidade. O modo `NATURAL` usa a chave
de VID-04, o domínio `DIRECT_CHOICE`, os propósitos 50 e 51, a pessoa,
o segundo, o fato e a posição zero. Um inteiro uniforme entre 0 e 9.999
é comparado ao limiar no instante correspondente. Guardar o recibo e o
limiar. Separar as medições de casos dirigidos das observações espontâneas.

## Lista de testes anterior à implementação

1. Transferir a pessoa durante a gestação pela autorização de LAR-05.
   Conservar a chave do caso, atualizar o domicílio e registrar um bebê com
   moradia na nova casa. Recusar mudança sem autorização.
2. Conferir a demanda de apoio antes e depois da mudança de etapa. Encerrar
   o vínculo na perda do único cuidador. Manter a identidade e a falta
   visível. Com mais de um responsável, conservar o outro.
3. Parar um segundo antes do nascimento, no segundo exato e depois dele.
   Reabrir em JSON, repetir o corte e comparar com salto único. Verificar
   uma única identidade, um incremento, idade inicial, ordinal local,
   recibos de VID-04 e consultas anteriores ao ingresso.
4. Conferir cuidado sem genitor declarado, lar sem vaga e falta de
   responsável desde a abertura. Distinguir parentesco, endereço e cuidado.
5. Recusar referência a pessoa inexistente, fato repetido, caso simultâneo
   na mesma pessoa e documento de retomada adulterado. Não publicar efeito
   parcial em caso de falha.
6. Em modo dirigido, terminar sem nascimento e encerrar um caso quando a
   pessoa acompanhada morre antes do desfecho. Em modo espontâneo, verificar
   estágio, contexto, recibos e estabilidade dos cortes.
7. Reordenar causas simultâneas, conservar o grafo anterior, verificar a
   capacidade do imóvel e impedir um vínculo retroativo com o bebê.
8. Reproduzir com oito moradores, mudança autorizada, nascimento e perda
   de responsável. Medir estado e hash em cada fronteira, comparar duas
   execuções, guardar custos e o primeiro corte divergente.

9. Com duas pessoas no mesmo lar e a última vaga em disputa, inverter as
   oportunidades e confirmar os dois fatos, ordinais e a única vaga.
   Recusar uma nova oportunidade que recicle o fato de um caso encerrado.
10. No controle espontâneo independente, exigir uma decisão de início
    por pessoa elegível e uma decisão de desfecho por caso iniciado.
    Não usar a pequena contagem observada como estimativa de frequência.
11. No empate entre perda da pessoa acompanhada e desfecho, cancelar o
    caso. Após restaurar uma perda, recusar nova mudança da pessoa falecida.
    No plano seguinte, validar as perdas anteriores e conservar a
    inelegibilidade. Recusar papel de cuidado ainda ativo para essa pessoa.

## Contrato das entradas

`createVillageBirths(context, raw)` exige uma abertura coerente de
[fundação](<village-foundation.md>), [vida](<village-life-stages.md>),
[família](<village-family.md>) e [moradia](<village-rights.md>).
Os livros do contexto são `foundation`, `life`, `family` e `housing`.
A filiação e as datas exatas precisam concordar. Uma transição residencial
posterior à abertura deve entrar pelo plano. A abertura valida os quatro
livros e o plano antes de publicar uma continuação.

O plano de versão 1 tem `formatVersion: 1` e três listas fechadas.
Os fatos distintos são inteiros sem sinal. Todos os participantes já
precisam existir na abertura. O relógio de campanha vai de 0 a
4.294.967.295 segundos e o desfecho precisa caber nesse intervalo.

| Lista | Campos e significado |
| --- | --- |
| `opportunities` | `fact`, `at`, `carrier`, `context`, `mode`, `parents` e `caregivers`. Apenas o controle dirigido recebe `outcome`. Os genitores conhecidos são de zero a dois e os responsáveis indicados podem ser outras pessoas. |
| `moves` | `fact`, `at`, `resident`, `dependents` e `to` indicam a mudança da pessoa e dos dependentes declarados para um lugar. LAR-05 confere autorização e capacidade. |
| `losses` | Recibos terminais do coordenador, com `fact`, `at` e `resident`. Cada pessoa tem no máximo uma perda. A notícia do óbito não faz parte deste documento. |

O fato da oportunidade é a chave permanente do caso. Deve ser novo, a
partir de `identities.nextFact`, e respeitar os 24 bits da causa de TEM-02.
Os fatos de mudança e perda podem vir de outro livro. Toda chave do plano
fica reservada antes do primeiro ingresso. Repetir uma perda, um fato ou
um participante da mesma lista é inválido. Uma oportunidade simultânea a
outro caso ativo da mesma pessoa é recusada por `OVERLAPPING_CASE`.

## Curso, desfecho e moradia

A abertura processa o instante inicial. `advanceVillageBirths(state, target)`
fecha o intervalo posterior ao último corte até `target` inclusive.
O estado conserva os quatro livros, o plano normalizado, `cases`,
`births`, `losses` e `support`. Em `cases`, os campos `at`, `stageAt`,
`dueAt` e `finishedAt` são as datas de oportunidade, passagem à segunda
etapa, desfecho previsto e encerramento real. Uma data ausente vale
`null`. O campo `decisions` guarda as decisões efetivamente sorteadas.

| Fase | Efeito |
| --- | --- |
| `INELIGIBLE`, `NOT_STARTED` | Oportunidade encerrada por inelegibilidade ou pelo sorteio inicial |
| `EARLY`, `LATE` | Caso em curso. O endereço acompanha a pessoa por ocupação vigente |
| `INTERRUPTED` | Perda da pessoa acompanhada antes do desfecho, inclusive em empate |
| `NO_BIRTH` | Caso encerrado sem incremento |
| `BORN` | Ingresso consolidado uma vez e registrado em `births` |

A identidade recebe o próximo número de morador e um fato de criação
próprio. A data exata abre a posição `INFANT`. O contador local da família
de nascimento avança a partir do maior ordinal já usado. O grafo preserva
os vínculos e os sorteios anteriores. A consulta familiar de um instante
passado omite os membros que ainda não haviam nascido.

Cada incremento traz `fact`, `at`, `resident`, `caseId`, `carrier`,
`household`, `ordinal` e `housing`. Em `SETTLED`, LAR-05 reconhece uma
ocupação na casa da pessoa acompanhada pelo próprio fato de nascimento.
A condição `FULL` mantém o lar de referência e uma pendência de vaga.
Em `NO_HOME` falta uma ocupação ligada a um único domicílio. O lar e
o ordinal ficam nulos e o ingresso continua registrado. A ocupação não
altera título, posse, acesso ou a residência fundadora.

## Responsabilidade e perda

O cuidador indicado precisa estar disponível no papel funcional adulto
ou idoso, sem dependência própria e sem recibo de perda. O cuidado
adicional durante o caso exclui a própria pessoa. Após o nascimento,
um responsável indicado pode ser a pessoa que acompanhou a gestação.
O vínculo `CARE` pertence à família de VID-04. Uma perda encerra os vínculos
ativos correspondentes por novos fatos `END`, preservando as datas e os
outros cuidadores. Um checkpoint recebe exatamente o mesmo contexto de origem na retomada.
A perda já processada continua impedindo mudança de endereço ou início de
outro caso pela pessoa falecida.

Para iniciar **novo plano** após o fechamento, o coordenador fornece os
quatro livros consolidados e `context.losses` com os recibos terminais já
conhecidos. Uma continuação encerrada de VID-05 já traz esses campos.
Cada item contém apenas `fact`, `at` e `resident`. Uma lista omitida
declara que a revisão anterior não tem perdas. Os recibos anteriores
devem ter data até a abertura, sem vínculo de cuidado ativo da pessoa
falecida nem ação de moradia feita por ela após a perda. A validação
recusa livros incoerentes e duplicidade com as perdas do novo plano.
Para transferir um caso em curso, preservar a continuação original e a
mudança no plano. O início de um novo plano não substitui a retomada.

Para cada dependente vivo, `support` identifica `dependent`, `required`,
`caregivers` e `unassigned`. A demanda é o maior valor aplicável entre
a posição funcional e a fase atual. Sem responsável apto, todos os minutos
ficam sem atribuição. Com responsável, continua necessário verificar
agenda, acesso e comparecimento em [VID-03](<village-health.md>).
O controle de apoio não substitui a contabilidade de atendimento.

## Retomada, custo e limites

`checkpointVillageBirths(state)` registra versão 1 do formato e do
perfil, `at`, `plan` e o hash canônico da revisão. Na reabertura,
`restoreVillageBirths(context, raw)` usa os quatro livros originais e
reconstrói o corte. Divergência recusa a revisão com
`INVALID_BIRTH_CHECKPOINT`. O hash compara execuções. A origem confiável
dos documentos continua sob responsabilidade do coordenador.

Cada avanço ordena por segundo, prioridade e fato os marcos do plano
finito e executa somente o intervalo novo. A inscrição revalida as
coortes e o registro residencial. A restauração refaz o prefixo. O
cenário cobre uma criança por caso, com nascimentos simultâneos possíveis
em casos distintos. Somente pessoas da abertura podem agir no plano.
Outras camadas tratam realocação posterior, frequência populacional,
sucessão e o balanço de óbitos. O total de identidades mede ingressos
históricos, sem remover pessoas falecidas.

Consulte o [ADR 0060](<../architecture/adr/0060-village-births.md>),
as [entradas reproduzíveis](<../../eval/village/births/README.md>) e
a [medição](<../evaluation/2026-12-22-vid-05-village-births.md>).
