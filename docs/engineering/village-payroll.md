# Contratos e folha da vila (ECO-03)

## Lista de testes antes da implementação

1. Registrar a unidade, a oferta, a resposta e o turno. Separar o caixa
   da oficina do orçamento doméstico. Uma hora com tarifa de 2 por minuto
   rende 120 e transforma 10 kg de grão em um lote de moagem.
2. Interromper o trabalho por doença após 30 minutos. Contar o período
   prestado, liberar o grão e impedir a conclusão do lote. Retomar após a
   recuperação e pagar apenas os minutos novos da etapa seguinte.
3. Distinguir falta, impossibilidade de trabalhar na abertura, necessidade
   urgente e compromisso de cuidado. Excluir os minutos indisponíveis.
4. Repetir a jornada em oficina sem caixa e com caixa parcialmente reservado.
   Conferir as duas pontas da dívida e o dinheiro realmente recebido.
5. Encerrar o vínculo durante o turno ou depois dele. Preservar salários
   e atrasos acumulados. Recusar a reutilização do mesmo tempo ou fato.
6. Aceitar ajuda familiar sem remuneração e registrar o produto e o tempo
   sem criar mora. Recusar esse regime para trabalhador de outro lar.
7. Impedir que recusa da oferta, insumo indisponível, turno sem acesso,
   contrato errado, saldo doméstico ou promessa em duplicidade gerem salário.
8. Inverter as listas do cenário, reabrir o documento e conferir fatos,
   produção, recebimentos, atrasos, saldos e integridade da API pública.
9. Encerrar o vínculo no segundo 32.417 de uma jornada iniciada em 30.600.
   Conservar 1.817 segundos, 30 minutos remuneráveis e um único direito
   pelo fato de trabalho. A conciliação de VID-06 pode assim distinguir
   o corte de um segundo pagamento.
10. Comparar o cuidado já reservado na abertura com o pedido posterior
    que tenta ocupar parte de um turno em curso. O conflito de agenda
    precisa impedir que o pedido tardio retire horas do turno seguinte.
11. Cancelar uma perda prevista após uma interrupção por doença e fechar
    dois serviços simultâneos sobre a mesma conta sem duplicar caixa.
12. Abrir diretamente o fechamento da dispensa para conciliação externa.
    Conferir a identidade do trabalho entre diário e folha, a diferença
    de 50 nas duas contas e a preservação dos segundos do corte.
13. Conferir o mesmo turno contra uma morte acidental no instante da
    dispensa. Exigir uma única conta a receber no lar, zero pagamento
    duplicado no espólio e detecção do desvio de um segundo no corte.

## Escopo

`runVillagePayroll` recebe o contexto de ECO-01, a posição de vida e a
agenda já validadas. O documento estrito v1 traz o registro das unidades,
as ofertas, as respostas, os desligamentos, os turnos, as aberturas de
necessidades de VID-02, os compromissos e restrições de VID-03 e o plano
físico de ECO-02. Este primeiro perfil cobre um dia civil, com fechamento
na meia-noite seguinte. Cada entrada é sintética e reprodutível.

A conta de oficina pertence a uma pessoa no livro e é de uso exclusivo de
uma unidade produtiva durante o ensaio. A conta de recebimento pertence ao
domicílio do trabalhador. A pessoa que opera a unidade e um trabalhador de
seu lar podem pactuar trabalho familiar sem salário. Para emprego remunerado
a tarifa é um inteiro positivo por minuto completo prestado. A jornada
encerrada conserva os segundos exatos e descarta a fração final de minuto
para a folha e para a receita.

A resposta favorável constitui o contrato. Uma oferta recusada nunca pode
sustentar um turno. Uma demissão ou saída voluntária preserva o trabalho
já executado. A ocupação prevista permanece reservada no calendário para
impedir duplicação. O diário físico mede o serviço efetivo. O atendimento
não provoca transferência antecipada. A folha calcula o valor devido a
partir dos minutos novos e só depois usa o caixa livre para pagá-lo.
Cada atraso é um direito do trabalhador e uma obrigação da unidade.

## Dados e ordem das decisões

A API é `runVillagePayroll(context, raw)`. O contexto combina fundação,
moradia, livro, agenda e ciclo de vida da mesma vila. A abertura do
inventário respeita o instante de vida. O fechamento `payday` é a próxima
fronteira de 86.400 segundos. Os identificadores e instantes são inteiros
sem sinal de 32 bits. A soma e o produto que ultrapassarem a faixa
monetária invalidam a execução inteira.

| Registro | Regra |
| --- | --- |
| `units` | Cada `id` designa uma oficina de tipo `WORKSHOP` e uma conta exclusiva cujo titular é `RESIDENT`. |
| `workers` | Uma abertura de VID-02 por trabalhador, conta de seu lar, moeda e níveis de necessidade. A lista de cobranças avulsas precisa estar vazia. |
| `offers` | Fato, instante, unidade, trabalhador que conhece a oferta de trabalho no local, modalidade e tarifa. `PAID` exige tarifa positiva. `FAMILY` exige zero e mesmo lar do operador. |
| `replies` | No máximo uma resposta por oferta, a partir da oferta e antes do fechamento. O fato do aceite identifica o contrato. |
| `exits` | No máximo uma saída por contrato, entre o aceite e a folha, por dispensa ou pedido da pessoa. |
| `shifts` | Fato de trabalho, contrato, início, fim e presença. Os turnos começam após a abertura ou nela, com contrato já aceito, e terminam até o fechamento. |
| `health` | Registro interno de VID-03 com episódios e compromissos de cuidado. |
| `workshop` | Inventário, fonte, materiais, chave e pedidos de ECO-02. Um pedido por turno com o mesmo `work`. A agenda provém dos contratos. |

Os fatos de emprego, de saúde e de trabalho não podem colidir entre si
nem com os fatos anteriores da fundação, moradia, agenda ou inventário.
A ordem canônica usa instante e fato para ofertas, respostas e saídas,
início e fato de trabalho para turnos. Cada intervalo é fechado à esquerda
e aberto à direita. A agenda de LAR-02 valida a reserva inteira, mesmo
em caso de falta. Uma segunda ocupação incompatível invalida a entrada.

## Tempo e produção

A abertura de um turno confere saída, presença, cuidado conhecido,
capacidade funcional e necessidades urgentes. Uma reserva de cuidado
aceita pode interromper um turno ao começar e ainda estar ativa no início
do próximo. Um pedido posterior encontra a ocupação do trabalho em curso.
Uma restrição clínica futura não abre espaço antes de ocorrer.
Espera e trabalho têm as mesmas taxas passivas neste perfil de VID-02.
Não há descanso ou consumo entre os turnos. A causa clínica continua no
registro privado. O resultado indica apenas `UNAVAILABLE` quando a
capacidade de trabalhar impede a prestação.

O primeiro corte entre saída, parada, necessidade, cuidado, restrição
funcional e fim do turno delimita os segundos de atividade. A hora de
saída também encerra um contrato que já prestou serviço. Uma perda de
material declarada para uma parada posterior ao corte não ocorre.
`activity` conserva o turno previsto e o término efetivo, os segundos,
os minutos e a razão. A reserva bloqueia outras marcações mesmo se a
oficina vier a recusar a execução por falta de insumo ou capacidade.
Essa recusa fica em `production.refused` e zera o serviço apurado.

A oficina usa a mesma execução física de [ECO-02](<village-production.md>).
Cada linha de `production.journal` comprova os minutos trabalhados na etapa.
A soma com progresso anterior vale para o produto. Somente os minutos
novos entram na remuneração. Uma etapa parcial pode deixar o material
livre e nenhum produto pronto, ainda com tempo remunerável. O contexto de
ECO-03 já contém o contrato aceito. O ensaio dispensa a simulação de
adiantamento do salário de uma oportunidade de LAR-06. Importar também
a promessa de pagamento da mesma jornada duplicaria o crédito.

## Fechamento e conciliação

A apuração segue o término efetivo e, em empate, o fato de trabalho.
Para cada serviço remunerado de pelo menos um minuto, `wages` associa
contrato, trabalho, pessoa, contas, moeda, instante e comprovante.
A conta da oficina mantém os valores já reservados. A tarifa vezes os
minutos efetivos dá o valor devido. `paidMinutes` é o menor valor entre os
minutos trabalhados e o quociente inteiro do caixa livre pela tarifa.
A diferença em dinheiro permanece em atraso mesmo se houver desligamento.

`production.ledger` mostra a situação antes da folha. O livro final
`ledger` só incorpora transferências realizadas. A ausência de pagamento
deixa `operationId` nulo. O quadro `outstanding` agrega os direitos e
obrigações por conta e moeda, com a mesma soma em cada lado. A identidade
do contrato e do serviço continua em cada linha de remuneração.
Um consumidor que concilia o espólio deve buscar o trabalho já apurado
antes de converter segundos interrompidos em direito, evitando duas
apropriações do mesmo trabalho. A [prova do corte](<../evaluation/2026-12-22-eco-03-village-payroll.md>)
verifica o registro disponível para essa conciliação.

O [ADR 0062](<../architecture/adr/0062-village-payroll.md>) delimita
o perfil. Este ensaio não executa sucessão, pagamento retroativo,
negociação ou distribuição do lucro. O [caso sintético](<../../eval/village/economy/payroll.json>)
e as [instruções de reprodução](<../../eval/village/economy/README.md>)
permitem reconstruir o fechamento a partir da abertura.
