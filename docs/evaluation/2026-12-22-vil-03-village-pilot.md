# VIL-03 — Um ano de trabalho, encontros e arquivo

As 12 fundações completaram as cinco repetições de cada par no Mac mini.
Foram 60 pares planejados, 60 iniciados, 60 concluídos, nenhum não iniciado,
nenhuma censura e nenhuma falha em qualquer classe. Os dois denominadores de
conclusão dão 60/60. Os 120 braços contínuos, 60 ramos e 240 leituras
conferiram com a referência. O ensaio permite congelar metas. A demonstração
de 50 anos, a garantia de cauda e os perfis SSD continuam em aberto.

## Plano e ambiente

A coleta de 22/12/2026 começou às 09h21min31s UTC e encerrou os pares às
09h25min26s. A revisão local `56390484dcaa37ec9226bc0dc8ce155f050cf814`
registrou a carga antes de abrir as fundações, sobre `d3644de`. O
[plano v1](<../../eval/village/performance/pilot-v1.json>), o
[inventário e as regras](<../engineering/village-pilot.md>), a
[análise prévia](<../engineering/village-pilot-analysis.md>) e o
[ADR 0077](<../architecture/adr/0077-village-pilot.md>) fixam os limites
e a ordem. Motor 0.12.0, presets 0.1.0, fundação, calendário e carga v1.
A campanha começou com os lares, oficinas, caixa, grãos e direitos de
[VIL-01](<../engineering/village-population.md>). O livro abriu com uma
obrigação por bloco ou cinco na crise.

Perfil `m1-8c-16g-usb-v1`, Apple M1, oito núcleos lógicos, RAM de 16 GiB,
macOS 27.2, APFS externo USB, Node v24.22.3 e Chromium 161.0.8219.4.
Energia de rede, processo em prioridade reduzida e máquina compartilhada.
A ponte não identifica o meio físico. O perfil SSD de desenvolvimento e o
portátil de R16 não foram ensaiados. O trabalho de uma conversa de oito
pessoas e 50 passos foi descartado. Houve doze referências sem cronômetro
e doze novos blocos descartados de aquecimento, cada um com referência,
os dois braços, persistência, ramo e leitura passiva no navegador.
O custo da abertura inicial do Chromium foi de 1068,0 ms.

Cada célula é um bloco, com cinco pares técnicos e ordem inicial ditada
pela chave 25077. Os prefixos das tentativas são Y770100, Y770200, Y770300, Y771100, Y771200, Y771300, Y772100, Y772200, Y772300, Y773100, Y773200, Y773300. Cada prefixo
recebe os sufixos `-R1` a `-R5` nessa ordem. Houve 30 inícios com o
diagnóstico e 30 sem ele. As leituras de junho e do fim do ano foram
feitas por dois processos novos, cada um com uma segunda leitura quente.
O cache do sistema não foi limpo. Sem chave, rede, inferência ou prosa.

## Atividade e exposição

H é a soma dos dias vivos. Eventos contam fases, turnos, propostas de
contato, reuniões, compras propostas, choques, ordens e pagamentos. Pico
é o maior lote diário. Pares possíveis somam as combinações de presentes.
Reuniões contam pares efetivos, e o pico resolvido usa um só turno.
Compras contam operações aceitas com custo positivo.

| Célula | H | Eventos | Pico | Pares | Reuniões | Pico resolvido | Compras | Óbitos |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| QUIET 100 | 36500 | 39056 | 108 | 0 | 0 | 0 | 0 | 0 |
| QUIET 200 | 73000 | 75556 | 208 | 0 | 0 | 0 | 0 | 0 |
| QUIET 300 | 109500 | 112056 | 308 | 0 | 0 | 0 | 0 | 0 |
| ROUTINE 100 | 36500 | 39742 | 120 | 1456 | 149 | 4 | 121 | 0 |
| ROUTINE 200 | 73000 | 76252 | 220 | 1456 | 159 | 4 | 121 | 0 |
| ROUTINE 300 | 109500 | 112754 | 320 | 1456 | 161 | 4 | 121 | 0 |
| FAIR 100 | 36500 | 40774 | 197 | 22640 | 417 | 24 | 181 | 0 |
| FAIR 200 | 73000 | 77276 | 298 | 22640 | 419 | 25 | 181 | 0 |
| FAIR 300 | 109500 | 113776 | 397 | 22640 | 419 | 24 | 181 | 0 |
| CRISIS 100 | 36010 | 39350 | 203 | 3226 | 173 | 23 | 127 | 2 |
| CRISIS 200 | 72510 | 75852 | 305 | 3226 | 175 | 25 | 127 | 2 |
| CRISIS 300 | 109010 | 112362 | 404 | 3226 | 185 | 24 | 127 | 2 |

A feira reuniu até 60 pessoas, com 1.770 pares possíveis em um só turno.
Na crise as cinco obrigações estavam vencidas e foram pagas. As duas
ordens de despejo foram recusadas por falta de autorização. Duas mortes
no início do dia 121 retiraram 490 pessoas-dia em cada tamanho. Os
saldos fecharam nos três marcos. Nenhum caso passou de 404 operações
no instante, ante 65.536 permitidas. Cada agenda teve sete fases e não
criou eventos filhos. O limite do lote era 4.194.304.

A unidade física do diário é um registro diário com vetores de decisões.
O modelo de R05 usa outra granularidade. Aqui r é 365 dividido por H,
g conta duas participações por reunião divididas por H e b mede bytes
canônicos do diário por registro. A fração de choques usa mortes sobre
operações. A e B por H são médias em microssegundos por pessoa-dia.

| Célula | A por H | B por H | Eventos por H | r | g | b | Fração de choques |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| QUIET 100 | 0,500 | 0,668 | 1,07003 | 0,01000 | 0,00000 | 905,3 | 0,0000000 |
| QUIET 200 | 0,535 | 0,625 | 1,03501 | 0,00500 | 0,00000 | 1105,7 | 0,0000000 |
| QUIET 300 | 0,530 | 0,539 | 1,02334 | 0,00333 | 0,00000 | 1305,9 | 0,0000000 |
| ROUTINE 100 | 2,865 | 3,474 | 1,08882 | 0,01000 | 0,00816 | 2471,9 | 0,0000000 |
| ROUTINE 200 | 2,266 | 2,641 | 1,04455 | 0,00500 | 0,00436 | 2693,3 | 0,0000000 |
| ROUTINE 300 | 2,301 | 2,390 | 1,02972 | 0,00333 | 0,00294 | 2890,0 | 0,0000000 |
| FAIR 100 | 4,831 | 10,380 | 1,11710 | 0,01000 | 0,02285 | 14709,3 | 0,0000000 |
| FAIR 200 | 3,735 | 6,111 | 1,05858 | 0,00500 | 0,01148 | 14972,4 | 0,0000000 |
| FAIR 300 | 3,637 | 5,306 | 1,03905 | 0,00333 | 0,00765 | 15227,9 | 0,0000000 |
| CRISIS 100 | 3,838 | 4,933 | 1,09275 | 0,01014 | 0,00961 | 3504,3 | 0,0000508 |
| CRISIS 200 | 3,768 | 4,452 | 1,04609 | 0,00503 | 0,00483 | 3714,2 | 0,0000264 |
| CRISIS 300 | 3,491 | 3,753 | 1,03075 | 0,00335 | 0,00339 | 3909,2 | 0,0000178 |

## Motor e diagnóstico

A identifica o motor sem rastro e B com rastro. Tempos anuais em ms,
diferença B menos A, variância amostral em ms² e médias por evento
em microssegundos. O p95 usa o quinto valor ordenado da célula. Uma
diferença negativa em uma execução pode refletir escalonamento e cache.

| Célula | Média A | p95 A | Média B | p95 B | Δ médio | Var. Δ | A por evento | B por evento |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| QUIET 100 | 18,27 | 23,26 | 24,38 | 29,11 | 6,12 | 15,95 | 0,47 | 0,62 |
| QUIET 200 | 39,08 | 43,25 | 45,66 | 56,45 | 6,58 | 44,75 | 0,52 | 0,60 |
| QUIET 300 | 58,05 | 73,14 | 59,04 | 71,31 | 1,00 | 207,09 | 0,52 | 0,53 |
| ROUTINE 100 | 104,58 | 131,62 | 126,79 | 145,12 | 22,21 | 579,61 | 2,63 | 3,19 |
| ROUTINE 200 | 165,42 | 182,05 | 192,79 | 229,37 | 27,37 | 2256,52 | 2,17 | 2,53 |
| ROUTINE 300 | 251,97 | 276,64 | 261,71 | 319,00 | 9,74 | 4968,07 | 2,23 | 2,32 |
| FAIR 100 | 176,35 | 198,15 | 378,87 | 396,96 | 202,52 | 709,70 | 4,32 | 9,29 |
| FAIR 200 | 272,67 | 298,21 | 446,09 | 485,63 | 173,42 | 3119,00 | 3,53 | 5,77 |
| FAIR 300 | 398,27 | 424,89 | 581,00 | 629,69 | 182,73 | 4193,38 | 3,50 | 5,11 |
| CRISIS 100 | 138,19 | 193,00 | 177,62 | 214,57 | 39,43 | 953,64 | 3,51 | 4,51 |
| CRISIS 200 | 273,23 | 300,29 | 322,85 | 351,67 | 49,62 | 823,59 | 3,60 | 4,26 |
| CRISIS 300 | 380,51 | 435,58 | 409,16 | 460,28 | 28,65 | 7437,14 | 3,39 | 3,64 |

Custo médio das fases de A e coleta explícita do rastro em B, em ms.
O delta pareado inclui efeitos indiretos. O rastro não é somado ao delta.

| Célula | Início | Relógio | Percepção | Decisão | Livro | Memória | Selos | Rastro |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| QUIET 100 | 10,51 | 1,20 | 0,03 | 0,44 | 0,08 | 0,87 | 5,15 | 4,31 |
| QUIET 200 | 21,77 | 1,23 | 0,03 | 1,03 | 0,09 | 1,71 | 13,22 | 6,39 |
| QUIET 300 | 29,38 | 2,83 | 0,04 | 1,67 | 0,12 | 3,45 | 20,56 | 8,29 |
| ROUTINE 100 | 7,83 | 1,91 | 15,97 | 3,78 | 57,86 | 1,30 | 15,94 | 23,10 |
| ROUTINE 200 | 21,68 | 2,94 | 31,87 | 4,19 | 75,21 | 3,02 | 26,51 | 26,39 |
| ROUTINE 300 | 33,32 | 3,92 | 62,21 | 6,99 | 112,82 | 4,83 | 27,87 | 30,29 |
| FAIR 100 | 7,71 | 2,07 | 25,10 | 13,00 | 112,93 | 2,05 | 13,50 | 177,65 |
| FAIR 200 | 21,28 | 3,02 | 48,20 | 14,75 | 158,80 | 3,57 | 23,06 | 164,49 |
| FAIR 300 | 35,92 | 3,64 | 80,01 | 17,59 | 220,89 | 5,91 | 34,31 | 192,48 |
| CRISIS 100 | 14,19 | 27,50 | 20,16 | 3,82 | 59,73 | 1,18 | 11,60 | 37,80 |
| CRISIS 200 | 19,18 | 57,92 | 52,33 | 8,42 | 111,83 | 2,74 | 20,81 | 49,55 |
| CRISIS 300 | 33,70 | 90,82 | 82,47 | 7,36 | 134,65 | 4,00 | 27,50 | 43,16 |

## Publicação, abertura e apresentação

Os [blocos e leitores](<../engineering/village-pilot-storage.md>) usam
gzip e os manifestos de ARQ-03. As duas primeiras colunas numéricas
medem bytes canônicos e escritos. Os tempos de gravação usam a publicação
inteira em ms. Os pares F e Q dão p95 em ms de processo frio e leitura
quente em junho e na virada do ano. Tela cobre abertura, montagem, dois
quadros e leitura de um resumo passivo. A latência do site completo e a
abertura de uma revisão de dez anos continuam sem medição neste piloto.

| Célula | Brutos | Gravados | p50 grav. | p95 grav. | Junho F | Junho Q | Fim F | Fim Q | p95 tela |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| QUIET 100 | 513887 | 37030 | 138,1 | 145,9 | 46,2 | 25,4 | 55,8 | 24,7 | 191,1 |
| QUIET 200 | 723967 | 47193 | 173,4 | 224,1 | 56,1 | 29,1 | 62,4 | 41,1 | 239,7 |
| QUIET 300 | 934034 | 56462 | 188,4 | 208,8 | 83,5 | 49,5 | 84,0 | 46,9 | 187,0 |
| ROUTINE 100 | 1408256 | 93899 | 240,2 | 253,5 | 80,4 | 40,4 | 85,7 | 37,7 | 225,8 |
| ROUTINE 200 | 1626875 | 106894 | 269,5 | 282,8 | 91,1 | 41,3 | 99,0 | 50,2 | 183,2 |
| ROUTINE 300 | 1835339 | 118703 | 294,4 | 327,5 | 91,6 | 47,4 | 110,6 | 55,4 | 215,9 |
| FAIR 100 | 6664755 | 238077 | 798,1 | 5058,4 | 201,4 | 169,1 | 220,0 | 193,6 | 238,5 |
| FAIR 200 | 6895681 | 251360 | 819,8 | 877,4 | 208,4 | 187,3 | 213,7 | 200,0 | 203,9 |
| FAIR 300 | 7128982 | 259927 | 849,9 | 920,4 | 225,2 | 194,3 | 257,8 | 201,5 | 235,1 |
| CRISIS 100 | 1889426 | 110066 | 298,2 | 332,1 | 103,6 | 76,2 | 98,1 | 42,3 | 193,9 |
| CRISIS 200 | 2119918 | 124763 | 335,8 | 338,5 | 106,0 | 73,5 | 97,6 | 56,0 | 203,1 |
| CRISIS 300 | 2342808 | 136145 | 355,0 | 389,1 | 118,2 | 70,6 | 113,5 | 70,0 | 190,0 |

A gravação mais lenta foi `Y772100-R3`. Dos 5058,37 ms,
6,50 ms foram publicação dos arquivos e
4482,15 ms sincronização. O p50 da célula foi
798,12 ms. O valor extremo foi mantido.
Nenhuma causa de hardware foi inferida. O maior pico de espaço do conjunto
temporário foi de 299.008 bytes.

## Reconciliação do tempo e da memória

Somas por tentativa antes dos percentis. A + gravação e B + gravação
compartilham a publicação da mesma revisão. A parede do par inclui os dois
braços, toda a passagem pelo arquivo, o ramo, a página e o resíduo do
coletor. A CPU soma o processo principal e o trabalho registrado pelos
leitores. Valores em ms, exceto Δ RSS, a diferença média entre variações
dos processos em MiB. A alternância não isola coleta de lixo ou cache.

| Célula | p95 A + gravação | p95 B + gravação | p95 ramo | p95 parede | Média resíduo | p95 CPU | Média Δ RSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| QUIET 100 | 162,64 | 170,47 | 36,54 | 1796,56 | 26,32 | 2090,65 | -0,44 |
| QUIET 200 | 260,79 | 264,97 | 53,74 | 1985,20 | 37,08 | 2283,26 | 0,15 |
| QUIET 300 | 281,92 | 277,88 | 69,48 | 2161,57 | 50,47 | 2457,04 | -0,39 |
| ROUTINE 100 | 377,57 | 388,89 | 102,99 | 2318,12 | 80,71 | 2675,76 | 0,56 |
| ROUTINE 200 | 451,58 | 512,14 | 152,47 | 2616,55 | 85,72 | 2919,83 | -0,16 |
| ROUTINE 300 | 565,19 | 646,47 | 206,24 | 2948,76 | 103,49 | 3215,41 | 1,16 |
| FAIR 100 | 5225,61 | 5455,33 | 188,11 | 8535,84 | 418,13 | 4498,83 | -2,42 |
| FAIR 200 | 1175,61 | 1363,03 | 236,60 | 4596,19 | 436,06 | 4835,88 | -0,67 |
| FAIR 300 | 1345,27 | 1463,54 | 331,99 | 5036,79 | 471,07 | 5186,40 | -3,76 |
| CRISIS 100 | 472,78 | 494,63 | 119,84 | 2581,79 | 109,12 | 2900,39 | 0,92 |
| CRISIS 200 | 638,83 | 690,20 | 163,58 | 2996,15 | 125,88 | 3283,47 | 0,94 |
| CRISIS 300 | 791,79 | 849,35 | 227,18 | 3449,52 | 137,86 | 3725,64 | 1,59 |

A amostragem do grupo a cada 400 ms mais as consultas registrou pico de
1.198 MiB, mínimo recuperável de 5.793 MiB e duração total de 256,6 s
com o encerramento do navegador. A marca máxima individual foi de
625,34 MiB. A soma amostrada pode contar páginas compartilhadas duas
vezes e perder picos entre leituras. O supervisor encerraria o grupo a
2.304 MiB, com pressão anormal ou com menos de 3.584 MiB recuperáveis.
Os limites de 180 s de parede e CPU foram aplicados também ao par inteiro.

## Conferência dos ramos

Cada ramo reconstruiu a fundação a partir da entrada validada e executou
os 184 dias que faltavam. O diário resultante, estado, agenda, próximo
sorteio, censo e livro foram confrontados com a execução contínua.

| Célula | Dia 181 | Dia 365 | Agenda final | Resultado seguinte | Reproduções |
| --- | ---: | ---: | ---: | ---: | ---: |
| QUIET 100 | `aab651271f8f06ef` | `2512ad8cc16d65cb` | `96238e8328c40800` | 90 | 5 |
| QUIET 200 | `7a2b2ee9f5ed493f` | `044c428d59d88fc6` | `96238e8328c40800` | 182 | 5 |
| QUIET 300 | `e3bd1bce001630cd` | `a08d19a256494c24` | `96238e8328c40800` | 212 | 5 |
| ROUTINE 100 | `e0c876c619ddd41b` | `0bddd21a767fcffa` | `96238e8328c40800` | 99 | 5 |
| ROUTINE 200 | `c45508657a1084da` | `4e342772ca3d3a01` | `96238e8328c40800` | 171 | 5 |
| ROUTINE 300 | `37d184b65e5ba22a` | `261ccdb40b52dd0d` | `96238e8328c40800` | 41 | 5 |
| FAIR 100 | `739c9c7611bb11f4` | `52e74d2a10a3c6aa` | `96238e8328c40800` | 42 | 5 |
| FAIR 200 | `cc970e15d50a8adb` | `8a1ceb1c39b595eb` | `96238e8328c40800` | 93 | 5 |
| FAIR 300 | `3034fdeb0bb7f5de` | `496ffa2d8351093f` | `96238e8328c40800` | 50 | 5 |
| CRISIS 100 | `14afd35629a35a39` | `231aa6e9030daf79` | `96238e8328c40800` | 82 | 5 |
| CRISIS 200 | `90119b77359c6e8b` | `afc8c805bb185505` | `96238e8328c40800` | 186 | 5 |
| CRISIS 300 | `40ce968e9c1e67f0` | `35029a508065c86c` | `96238e8328c40800` | 124 | 5 |

## Metas e limites da evidência

A [ficha de orçamento](<../../eval/village/performance/budget-sheet.json>)
preserva as hipóteses iniciais. Seguindo os pisos e tetos registrados,
as metas de média e p95 do motor ficaram em 15/30, 30/60 e 45/90 segundos
para 100, 200 e 300 iniciais. Gravação em até 12, 12 e 18 s e diagnóstico
adicional em até 1, 2 e 2 s. Para 100 iniciais, quadruplicar o pico de
publicação daria mais de 20 s. O teto de 20% do envelope fixou 12 s.
A gravação observada coube nesse teto, com menos margem que a desejada.
O limite anual de bytes escritos ficou em 16 MiB. O p95 da tela
fica limitado a 960, 960 e 950 ms. A combinação das camadas mantém 60,
120 e 180 s por ano. O alvo de 50, 100 e 150 min é um prazo externo a
verificar em campanha completa. O portátil mantém os prazos dobrados de
R16, pico de 1,5 GiB e latências frias de 5 e 30 s, sem alegação de alcance.

A maior variância das diferenças foi 7.437,14 ms². Para o efeito de 1 s,
o cálculo aproximado do plano dá 0,0583 par, arredondado a um. Essa
estimativa reflete ruído técnico, sem estimar a variação entre fundações.
Mantemos cinco repetições por condição em VIL-05. As 12 fundações deste
ensaio ficam excluídas, assim como os aquecimentos e seus descendentes.
Para uma garantia de cauda de retomada faltam 59 ensaios independentes
sem ultrapassagem. VIL-05 mede os extremos com o perfil próprio.
Sem confirmação de cauda, a conclusão fica restrita às tentativas
observadas. O piloto não mede a qualidade do texto nem o realismo histórico.

## Artefatos e reprodução

- A [distribuição](<../../eval/village/performance/pilot-distribution-v1.csv>)
  contém 804 séries. Cada linha traz população, densidade, chave baixa,
  n, medida, média, mediana, p95, mínimo, máximo e variância amostral.
- Os [cortes](<../../eval/village/performance/pilot-cuts-v1.csv>) trazem
  as três assinaturas, contagens, chave, resultado seguinte e incrementos
  de bytes de cada bloco. As células vazias no dia zero indicam ausência
  de publicação. Os valores zero nas medidas de atividade são observações.
- SHA-256 do plano `6908db271033c143a9516282fead3a2255ff7ad4323d1d0d5ac4222689a171fa`.
- SHA-256 das 147 linhas JSONL privadas `9f10ade16f5729097de48adf40649041237cb183057c93880683ec0e092d10fb`.
- SHA-256 da lista ordenada de fontes da coleta `aebc8dd3c016e41e64dda9c36446bf3179ef5ea6fb4d107ba3fc6f7cc9b3581d`.
- SHA-256 da distribuição `d5e4ee7ec2d38a2e68de1594edf99a3d34fdb74ee3172c97d8366527f4072677`.
- SHA-256 dos cortes `40a8144e5ec79760670e333f06c1fc992422a2b09e24cfa08b353825c7678404`.

Na raiz, com Node 24 e Chromium do Playwright, executar o
[controle](<../../scripts/eval/pilot-run.ts>) com `node scripts/eval/pilot-run.ts control`.
Para reproduzir a carga usar `node scripts/eval/pilot-run.ts pilot` com
saída para um arquivo privado novo e as mesmas proteções de recursos.
Executar `node scripts/eval/pilot-report.ts ARQUIVO` para a reconciliação e
`node scripts/eval/pilot-tables.ts ARQUIVO` para os dois CSV consecutivos.
A nova medição terá outra identidade. Seus tempos não substituem esta
evidência. Não abrir o conjunto reservado ao repetir o piloto.
