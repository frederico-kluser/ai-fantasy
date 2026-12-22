# Conferência demográfica de dez anos

VID-07 audita as mesmas vidas de [VID-05](<village-births.md>) e as saídas de
[VID-06](<village-mortality.md>). O [protocolo](<../../eval/village/demography/README.md>)
fixa as entradas e os testes antes de observar cada amostra. O
[ADR 0067](<../architecture/adr/0067-village-demography.md>) registra as escolhas.
Todos os tempos são segundos da vila. A análise funciona sem rede e sem modelos.

## Aberturas e saídas

O ensaio sem descendentes preserva oito identidades datadas e usa uma
genealogia vazia. O cenário dirigido parte das duas famílias de LAR-01.
A gestação acompanha 0 na mudança no dia 120 e termina no dia 240.
A filiação de 8 é conferida em três gerações. A morte de 1 ocorre no segundo
seguinte ao parto. Primeiro se registra quem dependia de 1 no espólio.
Depois se confere a responsabilidade sem titular no ponto reaberto.
O novo termo de cuidado atribui a tarefa a 0. Os 80 minutos são a demanda
diária de VID-03 para dependência completa. A presença efetiva requer
ainda uma reserva e o atendimento na agenda de cada um.

O controle de capacidade abre o mesmo residente 0 no cenário de
[VID-02](<village-needs.md>) em 28.800, com um segundo de incapacidade
em 28.801. Consultar o instante anterior, a abertura e a recuperação
isola o impedimento de trabalhar. Os três pontos descrevem função.
Este cenário não usa fisiologia clínica. A agenda terminal de 1 exercita
intervalos adjacentes de um segundo de cuidado. A pessoa só pode iniciar
uma ação se estiver viva no instante e a atividade anterior conserva o
tempo decorrido.

Na trajetória livre, quatro oportunidades naturais de gestação têm a
mesma chave de família. As chaves de mortalidade distinguem os doze
cenários. Para cada fundador, a primeira proposta terminal vem do relógio
individual desde o instante zero. Aplicar ao primeiro trecho só os fatos
que ocorreram até o parto. Na reabertura, usar a posição atual do próximo
identificador para os recém-nascidos. Levar no plano seguinte todas as
saídas posteriores de fundadores e crianças. Os perfis v1 atribuem riscos
de fundo apenas à etapa de idade quando não há choque nem restrição.
Assim, registrar o nascimento não exige sortear de novo a saída de um
fundador. A população observada após dez anos permanece censurada à direita.

## Dois livros independentes

Em cada ano o censo seleciona quem já nasceu e ainda não morreu. O saldo
anterior mais entradas menos saídas deve igualar a quantidade de pessoas
distintas do censo. O intervalo dos eventos é aberto à esquerda e fechado
à direita. Para o tempo exposto contam os segundos entre entrada e saída,
sem o segundo terminal. A soma de dez anos precisa coincidir com a soma
dos relógios individuais. A reabertura por ano usa o recibo de VID-05 e
compara o hash ao avanço direto e os IDs vivos à lista do censo. Uma
falha de leitura ou conflito de fato interrompe a coleta.

No [controle de R09](<../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>)
o ano de observação começa no dia 180 da mesma gestação. A vila A inclui os
oito fundadores. A vila B usa os identificadores externos de 100 a 104.
O par 0 e 1 forma o vínculo no dia 1 e o dissolve no dia 250 do período.
O viajante 4 sai no dia 129 e chega no 130 com a viagem 45. O dia em trânsito
entra uma vez na população regional. Um acidente no dia 300 abre o inventário
em B. O controle usa dois semestres iguais e doze partes iguais do ano de
365 dias. Cada evento atualiza a conta de residência e a contagem bruta.
A fila rejeita uma segunda chegada sem nova partida.

## Exposições concorrentes

O exemplo analítico de R09 usa taxas sintéticas de 0,04 e 0,08 por ano.
A cada trecho a primeira saída consome a fração `1 − exp(−0,12 × duração)`
da massa sobrevivente. A primeira causa recebe um terço das saídas e a
segunda os dois terços restantes. Conferir cada incidência e a sobrevivência
ao final com tolerância absoluta de 1e-12 na referência de ponto flutuante.

A grade v1 de VID-06 usa 2²⁴ centros equiprováveis e escala de 10⁷ para
a taxa. As duas taxas são exatas na escala. A contagem dos pontos médios
introduz no máximo meio intervalo de probabilidade. Arredondar o limiar
para cima acrescenta no máximo uma unidade dividida pela escala, pois a
derivada da probabilidade de saída é de no máximo um. A soma dessas cotas
vale para a probabilidade acumulada da primeira saída na grade temporal.
Não é um limite para efeitos futuros em outras pessoas.

Para conferir o motor, o episódio funcional começa no dia 97 mais 17 segundos
e termina no dia 232 mais 13 segundos. O choque no dia 311 mais 7 segundos
encerra a exposição. Intersectar os segmentos de taxas com cada uma das
quatro partições. O tempo e o saldo inteiro devem permanecer idênticos.
Um segundo indevido após a morte precisa violar a comparação.
