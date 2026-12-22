# Primeiro mês com dois lares

## Protocolo E1 fixado antes da coleta

LAR-07 integra o [encontro](<village-encounters.md>), os
[direitos da casa](<village-rights.md>), a [rotina](<village-routines.md>)
e os [ramos](<village-branches.md>) segundo [E1](<../../ROADMAP.md#e1>).
A vila sintética de LAR-01 começa com duas famílias. O lar 0 toma 7 do lar 1
e paga 7 pelo aluguel. O lar 0 inicia a rotina sem caixa, com dívida de 7 e
direito de uso que dura além do mês. O salário de 9 vence no último segundo
do dia 15 ou um segundo depois. O dia civil do vencimento é 15. O instante
de apuração é o último segundo desse dia, 1.295.999. A moeda e o tempo
têm resolução inteira.

### Lista prévia de testes

1. Construir a agenda nos dois sentidos. Uma grade que percorre segundos e
   a fila de TEM-03 devem emitir os mesmos lotes. A liquidação precede a
   avaliação da mora. A abertura do dia seguinte precede a segunda cobrança.
2. Verificar o título de 4, o uso de 0 e quatro ocupações da casa 0 por
   fatos de LAR-05. Uma reclamação financeira por si só não encerra o uso.
3. Bifurcar o prefixo antes da intervenção. Parar após o fechamento do
   dia 15, validar a cópia serializada, recompor a continuação e comparar
   com a execução direta. Recusar uma cópia adulterada e abortar um instante
   incompleto antes de publicar.
4. Rodar os 30 dias sem operador. Saldo 2 sem mora no controle. Saldo zero,
   dívida 7 e mora no corte tardio. Após novo pagamento, dívida zero sem
   apagar a ocorrência. O acesso negado à oficina e o consentimento para
   lazer precisam de evidência própria.
5. Entregar a retratação apenas no ramo correspondente, comparar a percepção
   dos participantes e da pessoa ausente. Interromper uma fala de 15 segundos
   no sétimo. Conservar cinco segundos completos e dois de corpo.
6. Comparar os 96 cruzamentos, exigindo igualdade dentro de cada uma das
   quatro combinações de salário e informação. Comparar fatos, saldos, usos,
   recibos, crenças visíveis, agenda, tempo, sorteios e próximos endereços.
   Ler após cada lote e simular falha de leitura sem efeitos sobre o motor.
7. Numa série separada de 16 sementes consecutivas, admitir pedido, recusa
   e auxílio antes de apurar a mora. Recusar um convite em parte da série.
   Relatar as frequências observadas, inclusive as nulas. Não condicionar
   o sucesso a algum desfecho espontâneo.

A coleta usa o perfil 1. Cada execução termina no segundo 2.592.000 ou
na primeira divergência. Custo é tempo de parede por variante medido fora
do motor, com média e percentil 95 pelo posto superior. Sementes para o
controle de escolha e o choque comum são os pares (11, 23) e (11, 2).
O sorteio da série de auxílio muda apenas a primeira palavra da escolha,
de 1 a 16. Os cruzamentos dirigidos ficam separados dessa série.

### Segunda verificação após a leitura da primeira série

A primeira amostra de 96 cruzamentos e 16 sementes mostrou paridade, mas a
revisão encontrou atalhos que os pares equivalentes não distinguiam. Repetir
com as mesmas sementes, sem apresentá-las como amostra inédita.

- Na fundação não há resposta de ajuda ou de convite futuros. A disposição
  para ajudar sem pedido não gera aceite. O compromisso de ajuda só cobre
  falta de caixa e precisa anteceder a cobrança.
- No dia 15 restaurar no bloco a agenda futura inteira, com ID, fase, instante
  e operação. Recusar um bloco alterado. Na prova de intervenção mudar só o
  instante do recebimento, com o mesmo modo de continuidade nos dois braços.
- Não publicar a correção antes do seu instante. Conferir a privacidade de
  todos os oito moradores. Entre o início da reunião e a conclusão, apenas
  o compromisso anterior está público. Comparar a versão do ouvinte antes
  e depois da correção com recibos dos dois domicílios.

### Ordem de execução e custos

As três coletas de ajuste com os mesmos casos percorreram as variantes
em blocos fixos. A coleta publicada mistura as 96 posições para evitar que
aquecimento e ordem de inserção sejam confundidos com calendário e retomada.
A lista de testes inclui uma permutação completa, estável e diferente da
enumeração original e das sequências por bloco. Usar a chave exclusiva
(7, 96), endereço por índice, domínio DIRECT_CHOICE, propósito 7, causa
2025, posição e instante zero. Empates no número sorteado respeitam o índice.
Não mudar a chave do motor. O primeiro caso de cada combinação de intervenção
serve como referência de igualdade, sem meses adicionais de aquecimento.

São 36 eventos externos por mês, com no máximo uma repetição do prefixo
para conferir uma restauração. A falha de uma asserção encerra a execução.
A coleta de desenvolvimento tem como limites 2.600 MiB no grupo de processos
e 60 segundos para o conjunto dos casos dirigidos. Informar o custo total por
execução e por modo de calendário e retomada. A exposição é uma fundação,
sem reserva para inferência de frequência ou juízo humano.

### Releitura do caso

Conservar todos os dados determinísticos no caso de referência. A leitura
do arquivo deve recusar uma soma alterada ou um percurso de casos incompleto.
A única exclusão na comparação é o tempo de execução medido fora do motor.

### Origem para a revisão privada

Conferir no arquivo das falas de LAR-03 que a negação dá origem aos recibos
0 e 1. Quando a retratação é entregue, os dois recibos anteriores devem
permanecer intactos e só os moradores 0 e 1 recebem as cópias 2 e 3.
Recuperar esse arquivo diretamente da execução da reunião para a releitura
de PSI-02, sem publicar credenciais ou memórias privadas na vista do leitor.
