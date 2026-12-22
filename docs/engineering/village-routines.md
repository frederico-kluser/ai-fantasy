# Rotinas, tempo e renda da vila

> LAR-06 · 2026-12-22 · [Contrato da vila](<../architecture/village.md>) ·
> [Agenda](<village-visits.md>) · [Livros](<village-ledgers.md>) ·
> [Disputas](<village-transactions.md>)

## Protocolo antes dos testes

O caso sintético de duas famílias usa a fundação de LAR-01, presença de
LAR-02 e partidas dobradas de LAR-04. A entrada identifica um morador, sua
conta ou a da família residente, uma moeda, o dia contado desde zero, fadiga
e fome em pontos-base e as ofertas por intervalo. O dia tem 86.400 segundos.
Os intervalos de ocupação são semiabertos. Os horários são segundos absolutos.

A oferta identifica o fato de estadia, o local, atividade, intervalo e
preferência em pontos-base. A jornada tem uma contraparte, operação e valor
positivo. Refeição e lazer podem ter preço. O descanso é gratuito. O custo
vem da conta do participante e o salário vem da conta contratante. Por padrão,
a transferência ocorre no fim da atividade. Um turno pode especificar `payment.at`
a partir de seu fim até a meia-noite seguinte. À meia-noite a transferência
fica pendente para a abertura do dia seguinte. Antes dela, o salário só fica
disponível no segundo contratado. A mesma operação ou estadia não pode gerar
outra renda.

O conhecimento da oferta é o de LAR-01. Descansar exige abrigo. Refeição
usa a oferta de refeição e uma estadia de visita. Lazer em companhia requer
aceite, presença de lazer no mesmo local por todo o intervalo e atenção livre
dos dois. A agenda de LAR-02 decide acesso, capacidade e conflitos. Cada
opção viável no mesmo início compete pela maior pontuação. A espera rende
zero e vence empates em zero. Outro empate pessoal favorece o menor fato.
A pontuação soma preferência, variação monetária limitada a ±10.000 pontos
e a contribuição da necessidade. A fadiga soma no descanso e subtrai no
trabalho. A fome soma na refeição. Repetir lazer no mesmo local antes do
fim do intervalo de renovação reduz a preferência à metade, truncada.
Na rotina diária as necessidades representam a leitura inicial do dia.
O [perfil de necessidades de VID-02](<village-needs.md>) consulta a
escolha a cada intervalo com os níveis atuais e integra o estoque e as
interrupções. As escalas são hipóteses domésticas.

### Lista de testes de decisão

1. Simular jornada com salário 9, refeição de custo 3 e lazer gratuito. Fechar
   o dia com ocupação inicial, intervalos, deslocamentos e tempo livre, sem
   contar a presença dos amigos como trabalho. Conferir os dois lados do livro.
   Atrasar somente o salário e impedir que ele financie uma refeição anterior.
   Em E1, comparar a cobrança de 7 em 1.295.999 com salário de 9 no mesmo
   segundo ou em 1.296.000. Conservar a recusa da cobrança no segundo ramo
   e não creditar a mesma operação na retomada. Tentar reenviar a jornada
   já paga com outra operação e mudar o valor de uma pendência autêntica.
2. Num dia livre, recusar o convite sem companhia e considerar a alternativa a
   sós. Verificar o aceite, o intervalo completo, inclusive por duas estadias
   contíguas, e a atenção dos presentes.
3. Repetir hora extra contra descanso com cansaço diferente e medir o salário,
   a utilidade e o tempo da melhor alternativa viável preterida.
4. Recusar entrada proibida mesmo com oferta conhecida. Ocultar ofertas
   desconhecidas. Recusar despesas acima do saldo livre.
5. Impedir jornada duplicada, operação repetida, intervalo que invade o dia
   seguinte e sobreposição de horário. Recusar um deslocamento repetido com
   fatos diferentes para não descontar duas vezes o tempo em trânsito.
   Conferir o estado anterior.
6. Inverter a ordem de ofertas e conferir o diário, os recibos e o hash.
7. Comparar o ganho de lazer repetido dentro e fora da janela de renovação.
8. Recusar a renovação de uma reserva sem uso, mesmo com urgência maior.
   Confirmar expiração e competição por espera após uso. O controle que
   apaga a fila entre os blocos deve renovar indevidamente a vaga sem uso.
9. Repetir cem disputas do par fechado de urgência igual, uma vaga e quatro
   horas por bloco. Esperar 50 usos para cada participante e nenhuma
   sobreposição ou concessão consecutiva. Inverter os pedidos sem mudar os sorteios.
10. Enumerar os planos de dois blocos com uma cama e uma oficina. Comparar
    ganho imediato 18, distribuição uniforme com soma 51 em duas saídas,
    reserva consentida 33 e máximo 23 sob bloqueio global artificial.
    Retirar a informação do turno, retirar o consentimento e elevar a urgência
    de B separadamente.

## Contrato de execução

A função `allocateVillageDay({ foundation, visits, ledger, journal, pending }, request)` recebe
os registros já analisados de LAR-01, LAR-02 e LAR-04 e confere seus
invariantes antes de simular. O pedido passa por esquema estrito. A agenda,
o livro, o diário e as transferências pendentes de saída servem de entrada para a
chamada seguinte. A primeira abertura pode omitir `journal` e `pending`.
Esses dois campos pertencem ao histórico do motor. Uma retomada usa o diário
verificado da chamada anterior. O demonstrativo é local a esta chamada. Ele fecha um dia de um morador. A integração de
vários moradores deve observar a ordem de liquidação dos livros.

| Campo | Unidade e interpretação |
| --- | --- |
| `formatVersion` | 1, versão das duas entradas |
| `day` | Índice do dia civil inteiro a partir da época, dentro do horizonte u32 |
| `resident`, `account`, `currency` | Identificadores de pessoa, conta própria ou doméstica e moeda |
| `fatigue`, `hunger`, `preference` | De 0 a 10.000 pontos-base |
| `leisureCooldown` | Duração em segundos da redução após um lazer no mesmo local |
| `offers` | Alternativas com `eventId`, `place`, `from`, `until`, `activity` e `preference` |
| `payment` | `counterparty`, `operationId`, `amount` positivo em moeda inteira e `at` opcional para salário |
| `companion` | No lazer, pessoa convidada em `resident`, `accepted` e fato `meeting` |
| `time` | Segundos de compromissos prévios, trânsito, trabalho, descanso, refeição, lazer e tempo livre |
| `money` | Abertura, remuneração gerada (`accrued`), recebimentos (`income`), despesas pagas e fechamento |
| `pending` | Fato de estadia, instante e ordem de transferência pendente para a próxima abertura |
| `journal` | Escolha, melhor alternativa preterida e motivos das recusas em cada início conhecido |

A espera tem custo e duração programada zero. Os segundos restantes aparecem
em `time.free`. A pontuação monetária usa um ponto por unidade até o limite de
10.000 pontos em cada direção. Todas as alternativas do mesmo horário leem
a mesma agenda e o mesmo livro. A simulação de cada uma é descartável.
Somente o par agenda e livro escolhido segue para o próximo horário.

### Limite do dia e cobrança

As ocupações usam `[início, fim)`. A cobrança no último segundo pode usar
um salário liquidado naquele segundo. A rotina devolve o livro com os
recebimentos e gastos até esse limite. O consumidor pode então aplicar
uma cobrança por `runLedgerOrders` antes de abrir o próximo dia.
A remuneração gerada por uma jornada é `accrued` mesmo quando seu pagamento
ficou para a meia-noite. Somente o valor recebido entra em
`closing = opening + income − expenses`.

A entrada seguinte recebe `pending`, a mesma agenda, o diário anterior e o
livro já atualizado pela cobrança. O fato, o instante e a ordem com valor,
contas, moeda e operação precisam coincidir com o contrato da opção escolhida
no diário. O contrato de uma opção preterida não autoriza pagamento. A operação da meia-noite precisa referenciar uma estadia da
véspera, o mesmo morador e a conta adequada à atividade. O motor verifica
o identificador contra os recibos para impedir um segundo crédito. Uma
operação recebida da véspera conta em `income` e não volta a contar em
`accrued`. A recusa já registrada de uma cobrança permanece no livro.
A avaliação de mora contratual é responsabilidade do caso E1 em LAR-07.

## Reserva exclusiva

`runRoutineQueue` recebe `formatVersion`, a chave de sorteio de TEM-02 em
`drawKey`, um `resource` de capacidade um e `slots` em ordem temporal.
Cada bloco contém `from`, `until` e `claims`. O pedido identifica `holder` e
`operationId`, declara `known`, `consented`, `allowed`, `urgency` e `deadline`.
O ensaio também informa `used`, observado no fechamento do bloco se o pedido
venceu. O motor nunca usa esse sinal para desempatar o próprio bloco.

Um pedido por titular e bloco e uma única operação por pedido evitam dar
duas chances a quem repete o pedido. Blocos do mesmo recurso não se cruzam.
O árbitro de TEM-04 libera a vaga anterior, exclui quem não tem direito ou
perdeu o prazo e ordena por urgência, prazo e espera. Um empate usa o sorteio
uniforme endereçado da transação. Uma ausência, lacuna, recusa de elegibilidade
ou vitória encerra a espera acumulada. O titular sem uso perde a renovação
contígua. A última transação conserva a reserva até o fim do último bloco.
A função devolve os recibos, os sorteios e o histórico das concessões.

O ensaio em [cama e oficina](<../../eval/village/routines/README.md>) registra
a enumeração e as quatro políticas para o par fechado. Conhecimento e
consentimento vêm das entradas registradas. O árbitro de um recurso não
recebe os estados privados dos moradores.

A leitura de [metas materiais](<village-material-goals.md>) usa o saldo
de fechamento após descontar o dinheiro reservado. Ela reaproveita a
validação de conta, moeda, agenda e livro desta rotina. As propostas
não modificam o fechamento nem consomem o mesmo saldo em paralelo.

## Evidência

O [relatório da execução](<../evaluation/2026-12-22-lar-06-village-routines.md>)
liga cada saldo, duração e oportunidade preterida ao cenário correspondente.
Ao detectar duas liquidações para uma jornada ou acesso indevido, descartar
o candidato, conferir o fato de estadia e a operação do livro e reproduzir
aquele pedido antes de liberar as tarefas dependentes.

## Demonstração diária

O pedido externo em [day.json](<../../eval/village/routines/day.json>) serve
para conferir a composição das APIs públicas. Na fundação original de LAR-01,
o morador 0 deve escolher a jornada de 7.200 segundos em vez do descanso e
depois gastar 3 em 3.600 segundos de lazer individual. A companhia ausente
não recebe estadia ou pagamento. O saldo esperado é 26 e o tempo livre
esperado é de 54.000 segundos.
