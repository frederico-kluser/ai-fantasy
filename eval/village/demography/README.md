# Livro demográfico de dez anos

## Protocolo fixado antes da coleta

Base `8f09b58`. Ano de 365 dias e 31.536.000 segundos, tempo inicial zero,
calendário e perfis v1. A [abertura de VID-05](<../births/household.json>)
e os oito fundadores datados fornecem a família. A chave de família é
(17, 23). Para riscos a chave é (11, 23). Todos os casos são sintéticos.

1. No controle sem descendentes, retirar a ascendência da abertura, conservar
   os oito residentes durante dez anos e verificar a ausência de nascimentos.
2. Na linhagem 3 → 0 → 8, dirigir nascimento no dia 240, incapacidade
   transitória e morte de 1 no segundo seguinte ao parto. Conferir o
   inventário, os 80 minutos de cuidado reabertos, o novo responsável, a
   capacidade funcional e a proibição de atos póstumos. Reabrir antes,
   durante e depois da perda. Conferir cada ano direto e por retomada.
3. Em painel independente, sortear as oportunidades naturais de VID-05
   e expor cada pessoa desde sua entrada até a primeira morte ou o ano 10.
   Separar contagens, durações expostas e censura. Conferir oito aberturas
   mais nascimentos menos óbitos em cada corte contra a lista de vivos.
4. Em R09 abrir a gestação antes do período regional, iniciar o ano
   observado no dia 180 e comparar duas e doze partes. Unir, nascer,
   viajar com conta de trânsito, dissolver e abrir o espólio do migrante.
   Esperar 8 + 6 no meio, 8 + 5 no fim, uma entrada e uma saída da mesma
   identidade. Impedir dupla contagem também entre partida e chegada.
5. Conferir as incidências sintéticas 0,04 e 0,08 por pessoa-ano de R09 em
   1, 2, 12 e 365 intervalos. Usar tolerância absoluta de 1e-12 na referência
   contínua, 1/(2 × 2²⁴) + 1e-7 na grade v1 e erro zero na soma de exposições
   inteiras. Cruzar uma mudança funcional e detectar a inclusão intencional
   de um segundo após a perda de exposição.

Usar média e p95 de vinte chamadas aquecidas ao ensaio completo, medidas
fora do motor. A primeira divergência de pessoa, tempo, saldo, pendência
ou hash bloqueia o controle correspondente. Os casos dirigidos ficam
separados de todas as contagens espontâneas.

## Extensão após o piloto

O piloto de chave (11, 23) gerou um nascimento, zero óbitos e 2.817.504.000
pessoa-segundos. Mantenho esse resultado. Para observar a variação sob
outras chaves, fixo agora os doze valores de 0 a 11 para a palavra baixa
de mortalidade, com a palavra alta 23. A última chave é a repetição do
piloto. As oportunidades de gestação ficam idênticas. Para cada chave,
confrontar as identidades vivas de cada ano com o livro reaberto e a
exposição acumulada com os relógios individuais. Nenhuma trajetória com
erro pode ser descartada. Acrescentar os controles de registrar uma
segunda chegada para a viagem 45 e de admitir um compromisso da pessoa
falecida na própria fronteira do óbito ou um segundo depois. Conferir
também que o início de cuidado anterior ao óbito continua válido.

## Revisão do controle vazio

Na primeira execução completa, a genealogia vazia preservou 120 minutos de
demanda sem titular no primeiro ano. Os dois registros jovens de LAR-01 ainda
tinham ordinais de nascimento nos lares. Para representar um grupo sem filhos
desde a fundação, manter IDs e endereços, abrir todas as pessoas como adultas
de 30 ou 55 anos e retirar os ordinais no cenário de controle. Exigir zero
minutos de apoio sem titular nos dez anos e zero ordinais na abertura.
As demais amostras permanecem intactas. No controle de exposição, prolongar
o próprio segmento de risco por um segundo após o óbito.

## Controles após a revisão de 25d8311

O vetor de vivos observado foi 0, 2, 3, 4, 5, 6, 7, 8. Os cortes anuais
mantiveram a pendência de 40 minutos dos demais dependentes. Fixar a
conferência desses valores em cada ano. Trocar 8 por 1 sem alterar o
total e zerar a pendência são os dois desvios dirigidos para a conferência.
Para o tempo exposto, alterar juntos o último intervalo, a duração total
e o saldo do relógio, preservando a consistência entre os três. O instante
do choque e as taxas de VID-06 devem denunciar o segundo adicional.
