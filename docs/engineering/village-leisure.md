# PSI-07 · Interesse, companhia e custo do lazer

## Lista de testes anterior à implementação

1. Com o caixa vazio e um dia livre, recusar o passatempo pago e reservar
   uma hora para andar na praça. O tempo livre diminui em 3.600 segundos
   e o livro inteiro permanece igual. Sem tédio ou sem oferta visível, esperar.
2. Na mesma abertura, uma oferta desconhecida, negada na entrada ou em
   conflito com outra estadia não recebe pontuação. Um convite recusado
   ou aceito por um amigo distante perde para a caminhada possível.
3. Com aceite e presença do amigo, ocupar os dois horários e as duas
   atenções pelo mesmo intervalo, sem somar uma segunda hora de compromisso.
   Retirar só a evidência pessoal de amizade e observar outra escolha.
4. Escolher o passatempo pago com verba suficiente e transferir a quantia
   declarada uma vez. Limitar só a verba e manter o saldo livre da casa
   para outro uso. Comparar o benefício do morador, o preço e a alternativa
   preterida. Preservar a abertura em todos os caminhos.
5. Confirmar a experiência. Na repetição próxima, o prazer cai pela metade.
   Mudar o exercício ou esperar um dia desde o fim da atividade para
   recuperar a novidade. Verificar aquisição e perda de interesse em
   quatro repetições do assunto, com prazer de 5.000, 2.500, 1.250 e 625.
6. Só a prática confirmada do passatempo escolhido soma habilidade.
   Dois trechos de 30 segundos equivalem a um minuto. Rejeitar a
   confirmação de outra pessoa, evento, duração ou prática impossível.
7. Reordenar ofertas e reabrir um histórico serializado. Comparar hashes
   da escolha, da confirmação e do livro. Rejeitar recibos duplicados,
   sem estadia, futuros ou incompatíveis e valores pessoais alheios.
8. Rodar um caso com e sem companhia, com e sem orçamento e com
   repetições. Conferir agenda, custos, alteração de preferência e causas.
9. Na revisão, confirmar uma caminhada e trocar o recibo por um
   passatempo com prática. A mesma estadia de lazer não deve bastar
   para validar a troca. Recusar a retomada com um diário alterado,
   sem a referência de origem ou com uma referência de outra revisão.
   Conferir também o tipo da atividade escolhida ao registrar a prática.
10. Reabrir um encontro com a mesma atenção e as mesmas presenças,
    mas com o convidado em visita comum no lugar de lazer. A agenda de
    LAR-02 continua válida. A confirmação de companhia de LAR-06 exige
    que ele estivesse em lazer durante todo o intervalo.

## Hipóteses do perfil 1

O pedido delimita uma oportunidade comum `[from, until)` no mesmo dia.
`WALK` é gratuito. `HOBBY` escolhe um assunto e uma variação para uma
atividade individual. `VISIT` identifica a companhia e o aceite registrado.
O teto `budget` é a parcela autorizada para esse morador naquele horário.
O limite efetivo depende também dos fundos livres de sua conta pessoal ou
da conta doméstica. Salários previstos não contam como recebimentos.

Um gosto se forma por caminhada, assunto de passatempo ou pessoa visitada.
Começa em zero. Uma experiência nova tem prazer de 5.000 mais a metade
do interesse atual, com truncamento. Repetir a mesma variação do assunto
ou a mesma praça na atividade anterior desse gosto, antes de 86.400
segundos desde o fim, reduz o prazer anterior à metade. Após a confirmação
o interesse percorre um quarto da distância até o prazer, pelo menos
um ponto se forem diferentes. Um prazer abaixo de 1.000 na confirmação
extingue o interesse aprendido. Uma nova experiência pode reconstruí-lo.

O alívio do tédio é o produto em pontos-base do tédio pelo prazer.
O de solidão usa o vínculo pessoal com o convidado. O vínculo é a metade
da soma de confiança e apego menos raiva, limitada a 0–10.000.
Os sinais vêm da leitura de [PSI-05](<village-values.md>) do próprio
morador. Os pesos são 6.000 para lazer e 4.000 para companhia, com
curva linear e piso zero. A causa é o fato de estadia ou encontro,
respectivamente. O custo entra uma vez na [rotina](<village-routines.md>).

O diário guarda somente atividades confirmadas pelo coordenador.
A prática é um tempo medido dentro do passatempo. Cada minuto completo
de prática no mesmo assunto vale um ponto de habilidade, limitado
a 10.000. Os segundos restantes passam à próxima prática. Assistir,
pagar, permanecer no local ou simplesmente receber uma oferta não
gera habilidade. A projeção de planos futuros fica com os consumidores.

## Escolha e confirmação

`chooseVillageLeisure(ctx, request)` recebe o contexto de LAR-06 com
`foundation`, `visits`, `ledger` e os eventuais `pending` e `journal`.
`values` deve ser uma leitura pessoal de PSI-05 até a abertura. O campo
`history` recebe as confirmações de lazer anteriores do mesmo morador.
Começa vazio. Depois da primeira confirmação, a retomada usa sempre
o histórico completo da revisão correspondente. O coordenador conserva
`historyHash` em uma revisão autenticada independente do diário
serializado. A confirmação devolve a referência para a próxima abertura.
A agenda registra `LEISURE` e não distingue caminhada de passatempo.
Alterar apenas o recibo, omitir a referência de um histórico não vazio
ou apresentar uma referência incompatível devolve `INVALID_HISTORY`.

| Campo do pedido v1 | Interpretação |
| --- | --- |
| `resident`, `account`, `currency` | Morador, conta autorizada e moeda do livro |
| `budget` | Máximo inteiro de moeda autorizado para esse horário |
| `from`, `until` | Segundos absolutos, com término até a meia-noite seguinte |
| `boredom`, `loneliness`, `lowerDeficit` | Tédio, solidão e maior déficit inferior em pontos-base |
| `offers` | Lista de fatos de estadia com `eventId`, `place`, `pursuit` e eventual `payment` |
| `pursuit` | `WALK`, `HOBBY` com `topic` e `variation`, ou `VISIT` com `resident`, `accepted` e `meeting` |
| `payment` | `operationId`, conta `counterparty` e `amount` positivo |

O pedido, cada confirmação e o resultado de escolha usam
`formatVersion: 1`. Os tipos de atividade são valores do campo `kind`.
O motor omite ofertas desconhecidas. Para as conhecidas, simula a
rotina com preferência zero. Nesse controle a espera vence sempre.
A simulação verifica agenda, presença, acesso, aceite, reservas e
fundos para pagar o preço. O motor descarta esse rascunho. Exclui
também as opções de preço acima da autorização, com `BUDGET_LIMIT`.

O segundo cálculo parte da mesma abertura. Ele usa a preferência
obtida de PSI-05 para as opções viáveis. A redução por local de
LAR-06 fica desativada nessa chamada porque a repetição foi avaliada
por gosto. Cada ponto do preço até 10.000 subtrai um ponto da
preferência. O débito efetivo é o preço inteiro. A espera vence
empates em zero. Em empate positivo vence o menor fato de estadia.

- `options` contém os motivos pessoais de cada atividade viável em
  ordem de fato. Cada `benefit` conserva beneficiário, dimensões,
  causas e período. O `score` inclui o custo monetário. As duas
  parcelas permitem auditar a escolha sem repetir a cobrança.
- `refused` contém somente o fato e a razão da indisponibilidade.
  A rotina de LAR-06 exige lazer do convidado no mesmo lugar durante
  todo o intervalo e atenção livre dos dois. A pessoa que convida
  não precisa conhecer o restante da agenda do convidado.
- `chosen` é a opção vencedora ou `null` para a espera. `day` conserva
  o diário com a melhor alternativa viável preterida quando há disputa,
  as estadias, os encontros, o tempo e o livro. O consumidor decide
  se adota o rascunho. O diário de confirmação continua inalterado.

`recordVillageLeisure(result, report)` confere o fato de estadia
escolhido e o instante da conclusão. O recibo v1 informa `resident`,
`eventId`, `at` igual a `until` e `practiceSeconds` entre zero e a
duração total. Somente `HOBBY` admite um valor positivo. A saída
traz `history` atualizado e a mudança individual de interesse e
habilidade em `change`. A mesma confirmação sobre o mesmo resultado
reproduz a mesma saída. Os horários do diário precisam ser disjuntos,
anteriores à decisão e corresponder às estadias e aos encontros.
Para uma visita em companhia, tanto a confirmação quanto a reabertura
reutilizam a verificação de LAR-06 de lazer contínuo do convidado.
Uma presença comum no lugar pode satisfazer LAR-02 e ainda falhar
nesse requisito. No caso de divergência a reabertura devolve
`INVALID_HISTORY` sem identificar os demais compromissos do convidado.

## Uso pelo orçamento doméstico

O consumidor de ECO-05 pode testar a mesma oportunidade sobre a mesma
revisão com verbas diferentes. O preço e o benefício pertencem à opção
da pessoa. A autorização de um membro não reserva o saldo para outro.
O coordenador confere o caixa comum, escolhe um rascunho e atualiza o
livro antes de adotar outro gasto. Deve conservar `day.pending` e
`day.journal` para as transferências da meia-noite. Se descartar ou
interromper o plano, deve recompor a agenda e o livro da abertura e
reter a confirmação até ter uma atividade concluída.

A projeção completa pertence ao coordenador. A visão do participante
fica restrita aos seus motivos e recusas. A autenticação da revisão
e a medida da prática cabem ao coordenador. O motor confere a forma
dos dados e as correspondências com os fatos. O hash de estado serve
para comparação de revisões. O coordenador precisa verificar a origem
da referência, por isso não deve recalculá-la a partir do diário recebido.
Substituir os dois documentos sem verificar a origem invalida a garantia.
A escolha aplica a
mesma hipótese de uma hora inteira em todas as ofertas do
[ensaio](<../../eval/village/leisure/README.md>). O [relatório](<../evaluation/2026-12-22-psi-07-village-leisure.md>)
registra os resultados e o [ADR 0069](<../architecture/adr/0069-village-leisure.md>)
explica os limites.
