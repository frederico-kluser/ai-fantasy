# Capacidade funcional, interrupções e cuidado

> VID-03 · 2026-12-22 · [ADR 0056](<../architecture/adr/0056-village-health.md>)

## Regras do cenário

O motor combina a posição de [VID-01](<village-life-stages.md>), o estado de
[VID-02](<village-needs.md>) e um diário próprio de episódios e cuidados.
A unidade do relógio continua sendo o segundo inteiro. O tempo recebido
conta apenas minutos completos já prestados. Um episódio ocupa
`[from, until)` e precisa de fim explícito posterior ao início. A recuperação
no primeiro segundo livre retira a restrição daquele episódio. Episódios
sobrepostos continuam independentes. A consulta privada conserva a causa.
Outra pessoa atenta ao mesmo encontro recebe somente o sinal de atividade
reduzida. Compartilhar um lugar sem atenção não revela a causa nem o sinal.

As hipóteses são regras sintéticas da vila. Não estimam riscos, duração de
doença nem capacidade clínica. As categorias de posição vêm do perfil 1 de
VID-01. Os limiares de urgência vêm da [escala de necessidades](<village-needs.md>).
A demanda de 80 minutos e o caso com 50 vêm do exemplo de
[R09](<../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>).
Os demais tempos são múltiplos de 40 para testar a mudança de escala.

| Origem | Minutos diários requeridos |
| --- | ---: |
| Posição sem dependência | 0 |
| Posição com dependência parcial | 40 |
| Posição com dependência integral | 80 |
| `INJURY` ou `ILLNESS` em vigor | 80 |
| `INCAPACITY` em vigor | 120 |

Vale a maior demanda vigente. A falta atual é o máximo entre zero e a demanda
menos os minutos recebidos neste dia. Uma reserva que ainda não se realizou
não cobre falta. A dependência integral ou um episódio ativo exige cobertura
para comer, beber e lavar-se. Com cobertura suficiente o consumo continua
exigindo acesso e baixa do estoque. O cuidado recebido não encerra o episódio.
Durante o episódio, trabalho e lazer ficam indisponíveis. O trabalho também
exige capacidade positiva e cansaço abaixo da urgência. O lazer exige fome
abaixo da urgência. A leitura de hábitos contabiliza sono, trabalho e
consumos no diário de intervalos de VID-02.

A reserva aceita exige disponibilidade de ajudante e dependente,
consentimento, acesso e vagas no mesmo local. As estadias lógicas de
[LAR-02](<village-visits.md>) impedem sobreposição com trabalho, trânsito
ou outro dependente. O ajudante precisa ter posição independente e
disponibilidade funcional. A apuração compara o pedido com o trecho de
atendimento registrado. A disponibilidade local pertence aos fatos de
cada reserva. Um cálculo com informação completa serve apenas de controle.

## Lista de testes anterior à implementação

1. Lesão de trabalhador no segundo 7 de um turno. Encerrar nesse instante,
   registrar só o trabalho realizado e não pagar o salário. Repetir com
   cortes antes e no limiar, comparar agenda, caixa e hash.
2. Recusar uma atividade durante a restrição e admiti-la no instante de
   recuperação, ainda no dia do compromisso. Manter o bloqueio se outro
   episódio continuar. Recusar episódio sem fim válido.
3. Comparar doença e lesão diante da mesma pessoa atenta, com sinal idêntico
   e causas privadas diferentes. Conferir ausência de atenção e fim do sinal.
4. Exigir 80 minutos, reservar 50 e observar atendimento parcial ou ausente.
   Conferir 30 pendentes com 50 efetivamente recebidos. Recusar o ajudante
   sem acesso e conservar a pessoa que não recebeu cuidado.
5. Recusar duplicação de minutos por trabalho, trânsito ou outro dependente.
   Incluir o turno em curso quando a reserva chegar depois do seu início.
   Tratar o fim como exclusivo. Impedir que a oferta de ajuda conte quando o
   ajudante também está incapacitado.
6. Com apoio suficiente, ajudar no consumo sem dispensar a baixa no livro.
   Guardar histórico de sono, alimentação, água, higiene e trabalho.
7. No cenário de dois dependentes e dois cuidadores, comparar uma alocação
   local de 80 minutos ao teto de 160 obtido por enumeração independente dos
   vínculos consentidos. Reproduzir por ordem invertida e conferir os hashes.
8. Recusar referência desconhecida, identidade de fato repetida, duração
   incompatível, versão ou campo externo inválido.
9. Regressão da revisão de VID-03. Manter os 48 minutos conhecidos na
   admissão do turno quando a lesão começa no mesmo instante do cuidado ou
   um minuto antes. Conferir que uma reserva apresentada no segundo 30
   encontra a mesma ocupação com e sem o episódio futuro.
10. Se o despertador cair no começo de um compromisso de cuidado, preservar
    o alarme e a interrupção por cuidado no mesmo lançamento do diário.

## API e fronteiras

O registro de formato 1 contém duas listas, `episodes` e `care`.
A projeção usa uma continuação válida do motor, do tipo
`VillageNeedsState`, com o morador em `resident` e o instante em
`life.instant`. A versão 1 do perfil de necessidades permanece disponível
para as histórias sem diário funcional. A história de VID-03 usa as três
operações abaixo e conserva o diário junto da continuação.

| Operação | Resultado |
| --- | --- |
| `projectVillageHealth(state, registry)` | Projeção privada com episódios em vigor, limites funcionais, hábitos, compromissos do morador e demonstrativo de cuidado |
| `healthSignalFor(state, registry, observer)` | `null` ou um objeto com apenas `resident`, `at` e `signal` igual a `REDUCED_ACTIVITY` |
| `startVillageHealthActivity(state, registry, request)` | Admissão da atividade pedida no formato de VID-02, após conferir as restrições e o cuidado pendente |

O diário entra pelo esquema estrito. IDs e segundos absolutos são inteiros
de 0 a 4.294.967.295. Fatos de episódio, compromisso e estadias têm chaves
distintas, inclusive em relação às criações de identidade, à agenda vigente
e à estadia provisória. Moradores e locais precisam existir. Um erro de
estrutura recusa o documento. Uma reserva inviável conserva o motivo local
de recusa e não ocupa tempo de nenhuma das partes.

### Episódios e hábitos

Um episódio informa `fact`, `resident`, `cause`, `from` e `until`.
O cenário registra o início e a recuperação como instantes fixos.
As causas válidas são as três da tabela de parâmetros. A posição por idade
e os episódios formam o estado privado em cada leitura. Uma recuperação
não muda a posição de vida. As quatro permissões em `limits` separam
trabalho, convívio, autonomia para o consumo e possibilidade de consumo
assistido. Ter permissão funcional ainda exige vaga, acesso, saldo e tempo.

O campo `habits` conta segundos acumulados no dia em `restSeconds` e
`workSeconds`, inclusive a fração já vivida da atividade em curso.
`portions`, `drinks` e `washes` contam somente saídas confirmadas no
estoque durante o dia. A fadiga e a fome atuais já refletem as taxas de
VID-02. O histórico permite conferir as ações que as alteraram sem aplicar
uma segunda variação pelo mesmo intervalo.

### Reservas e atendimento

| Campo de um pedido em `care` | Regra |
| --- | --- |
| `fact`, `bookedAt` | Fato e instante do pedido, até o início da reserva |
| `helper`, `dependent` | Pessoas distintas |
| `place`, `helperStay`, `dependentStay` | Local comum e uma chave de estadia por participante |
| `accepted` | Aceite conjunto registrado no cenário. Uma recusa vale zero minutos. |
| `from`, `until` | Intervalo positivo, com duração múltipla de 60 segundos, dentro do mesmo dia civil |
| `received` | `null` para ausência ou um intervalo `{ from, until }` contido na reserva, fornecido pelo diário de atendimento |

A ordem de resolução é `bookedAt` e depois `fact`. São elegíveis os pedidos
do dia atual conhecidos até o instante consultado. O cálculo usa cópias
provisórias da agenda. Uma pessoa não pode ocupar dois papéis em intervalos
sobrepostos. A indisponibilidade do ajudante na abertura inviabiliza a
reserva. Um episódio que começa durante o atendimento limita o trecho
recebido ao seu início. A presença parcial conta os minutos inteiros
decorridos no intervalo declarado até o corte. A observação de um episódio
continua exigindo um encontro efetivo com atenção conjunta na agenda.
A reserva por si só não serve como prova de observação.

`care.required` representa demanda vigente. `reserved` e `received` somam
minutos do dia por dependente. `missing` é a demanda vigente ainda descoberta.
A ajuda suficiente libera o consumo assistido durante o dia. A contagem
não gasta uma nova cota de minutos por refeição. Em outro dia o cálculo usa
as reservas daquele novo dia.

Em [VID-05](<village-births.md>), a tabela de dependência também informa
a demanda diária do caso. Um vínculo de cuidado pode atribuir um
responsável à demanda e ainda faltar atendimento em VID-03. A reserva e o
comparecimento continuam exigindo seus próprios registros.

### Interrupção e retomada

A atividade aceita continua com `advanceVillageNeeds`. O primeiro início de
episódio durante trabalho ou lazer e o primeiro compromisso de cuidado
já conhecido podem encurtar a atividade. A marca de parada `restriction`
traz `HEALTH` ou `CARE`. Em empate entre os dois, a marca é `HEALTH` e a
reserva continua no diário. Alarmes, cobranças e urgências de VID-02 são
preservados no mesmo instante. A espera explícita permite observar a
passagem de tempo até a recuperação ou o atendimento. A leitura privada
de uma restrição futura pertence ao agendador do motor.

A admissão mantém três instantes separados. `active.until` conserva o
fim contratado, usado para decidir o salário. `active.stay.until` limita
a estadia provisória ao primeiro cuidado aceito e conhecido na admissão,
respeitando também o alarme. Um pedido que chega durante a atividade usa
essa ocupação. O alarme simultâneo ao início do atendimento mantém os
dois motivos no histórico. `active.restriction.at`, quando presente,
indica a primeira interrupção funcional ou por cuidado. Uma lesão futura pode encerrar a
atividade antes do compromisso sem revelar a novos pedidos que a pessoa
ficará livre mais cedo. Após a interrupção vale a estadia efetiva.

## Evidência e limites

O [ensaio de dois cuidadores](<../../eval/village/health/README.md>) inclui
o controle independente de atendimento. O [relatório](<../evaluation/2026-12-22-vid-03-village-health.md>)
registra a execução. A reserva representa uma proposta local de agenda
fechada. A ocorrência do atendimento é um fato de cenário, sem estimativa
de comportamento ou chamada a modelo. A coordenação de agendas alteradas
durante o dia e o replanejamento de compromissos no dia seguinte ficam
para a integração da vila. A projeção não concede acesso a dados privados
por parentesco, titularidade ou presença sem atenção.
