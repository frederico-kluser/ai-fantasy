# FUT-16

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_futures.rs>) executou a [ficha FUT-16](<../../engineering/society-dag.md#fut-16>) na revisão `85fe5ba4b173514375cfeb24211db0f69e3990a7`, sobre a base `32fcd0633bec04c44216d7f48e22ed34920bddf0`. A árvore ensaiada foi `9712455cbe504909a6a5a9cc48600559b8c46280`.

A [prova dos dois futuros](<../../engineering/native-futures.md>) conserva os registros diários de cada morador e os recibos particulares de uma compra a crédito. A semente de controle é 91, a conversa usa 11 e a revisão de regras é a da árvore técnica indicada abaixo.

- T1 · A compra do dia 3, as contas e as pendências coincidiam até o segundo 432.099. A primeira diferença foi a intervenção sobre o emprego em 432.100. Sem turno, Ana manteve cinco moedas e uma dívida de cinco porque protegeu uma moeda no vencimento. Com o turno recebeu cinco e quitou a dívida. No dia 15 o mesmo pedido de cinco recebeu uma recusa no ramo A e um pedido de esclarecimento no B. Os julgamentos foram −3.200 e −1.000. O tom 1 e os dois ouvintes permaneceram iguais. Em cada ramo, o avanço direto, a divisão com linhas invertidas e a continuação reaberta em processo separado produziram os mesmos arquivos no dia 30.
- T2 · No ramo B, uma nova compra fechou em três moedas. A única ordem adicional no diário físico trancou a porta em 1.296.408. Os dois caminhos terminaram com duas moedas para Ana e dezoito para o vendedor. Em 1.296.409 o controle consumiu a porção e reduziu o déficit em 1.200 pontos. A porta trancada deixou a porção paga sob custódia, o déficit intacto e uma tentativa pendente. Reenviar a chegada preservou o recibo.
- T3 · Sem proposta de retenção, a semente 11 encerrou o emprego. As sementes 29, 47 e 91 mantiveram o posto. Não houve relato nem recusa em nenhuma das quatro vilas. A ausência de relato manteve a avaliação em −2.000 inclusive quando houve atraso. A amostra foi fixada antes do sorteio e não sustenta uma estimativa para outras populações.

## Como interpretar as comparações

O saldo do empregador passou de cinco para zero no ramo B. A remuneração saiu da folha real. A soma dos caixas permaneceu em vinte. Os estoques domésticos cumpriram a identidade de estoque inicial mais produção menos consumo em todas as linhas verificadas. O pão financiado ficou com Ana. O pagamento de uma obrigação não conta como refeição.

No ramo A, a raiva de Ana chegou ao dia 15 com 2.100 pontos após a recusa. No B ela tinha zero. A reação do comerciante avisado sobre o atraso alcançou 1.200 no dia 6 e voltou a zero até o dia 30. A correção do dia 8 chegou à vizinha 3. O credor conservou a primeira informação. Os 97 residentes fora das três contas preservaram seus registros diários entre os dois ramos. Os arquivos privados da testemunha e da vizinha registram informações diferentes. A comparação de cada ramo com sua própria retomada inclui esses arquivos, as frações de necessidade, as linhas diárias, os próximos sorteios e as agendas de compra e de trabalho.

| Semente autônoma | Demissão | Relato ao credor | Recusa |
| --- | --- | --- | --- |
| 11 | Sim | Não | Não |
| 29 | Não | Não | Não |
| 47 | Não | Não | Não |
| 91 | Não | Não | Não |

A coleta preliminar dos quatro blocos Philox está em `counters.log`. A prova verifica as decisões no programa 16. As três larguras repetem os mesmos quatro mundos. O perfil varia a manutenção do emprego e a ocasião de contato. A compra inicial, a política financeira e o pedido do dia 15 são estímulos fixos. O último dia é um corte após a visita. A intervenção na porta é um ensaio isolado desse corte e não altera nenhum dos dois arquivos do mês.

## Escala e fronteira da medição

| Moradores | Dias | Concentração | Pessoas na fila de Ana | Decisões diárias | HCX1 em bytes |
| --- | --- | --- | --- | --- | --- |
| 100 | 30 | Dispersa | 12 | 3.000 | 300.096 |
| 300 | 30 | Dispersa | 37 | 9.000 | 900.096 |
| 100 | 30 | Feira | 100 | 3.000 | 300.096 |
| 100 | 15 | Dispersa | 12 | 1.500 | 150.096 |

HCX1 tem cabeçalho e soma de 96 bytes mais 25 palavras de quatro bytes por pessoa e dia. O índice é posicional. Uma continuação conserva o corte anterior enquanto constrói o novo. Para 300 pessoas, o corte de quatro dias tem 120.096 bytes, o novo tem 900.096 e a cópia serializada tem 900.096. Esses tamanhos são lógicos. A medição de RSS inclui também outros arquivos, estruturas de controle, transporte, alocadores e o processo supervisionado. A reserva do Metal inclui as regiões de entrada, saída, temporários e guardas do quadro HCS1 completo. Para 300 linhas são 3.686.400 bytes de quadro, em uma única alocação. As tabelas de margens registram a comparação entre previsão e uso amostrado.

A operação `scale` mede formação, escolha, evolução diária e gravação de HCX1 com os mesmos comprovantes comerciais do ramo B. A operação `restore` verifica e reconstrói o censo até o dia 15. A operação `advance` mede a continuação dos dias 16 a 30. A operação `restart` inclui a abertura do processo filho, a reexecução e confrontação do histórico social, o avanço e o retorno da cápsula. A janela `physical` inclui também a resposta repetida. O diagnóstico de transporte é uma passagem separada. A fila interna e a cópia exclusiva da GPU não possuem sensores isolados.

## Tentativas da prova

Na primeira coleta da revisão técnica `85fe5ba4b173514375cfeb24211db0f69e3990a7`, o modo comum completou os 1.971 despachos nas três larguras em 96.434.150 µs. A execução instrumentada concluiu 538 despachos na largura 64. A chamada seguinte, durante a captura do pedido de crédito, informou `Transport(Worker)` antes do marcador de conclusão. O último mundo autônomo completo era o da semente 29. Os registros em `first` conservam a tentativa. A amostra posterior indicou 67% de memória disponível e outra leitura, alguns segundos depois, indicou 52%. Esse erro de transporte agrupa várias causas. As leituras não demonstram a causa da interrupção.

A nova coleta manteve a mesma revisão, o mesmo consumidor, o executor supervisionado e todas as comparações. Um observador externo registrou em `telemetry.log` as mudanças de memória e pressão, sem modificar a admissão do dispositivo.

Na segunda passagem o modo comum voltou a produzir as mesmas respostas, em 93.026.911 µs. O modo instrumentado concluiu 13 despachos. A escuta do pedido do dia 3 parou durante o despacho 14, com a indicação `Dispatch` do trabalhador. O mesmo vetor de 26 palavras havia sido submetido no despacho 539 da primeira coleta. A telemetria auxiliar de `second-telemetry.log` não cobre cada autorização do supervisor.

A sonda `inspect` identificou a chamada ao programa 3. A mesma entrada devolveu as mesmas 28 palavras 64 vezes no modo comum e falhou na primeira execução instrumentada. A sonda `direct` chamou a interface do driver com o vetor inalterado para distinguir os motivos que a API pública agrega em `Worker`. A chamada instrumentada começou com 67% disponíveis. O trabalhador reportou `Dispatch` e o supervisor devolveu `Pressure`. O [supervisor](<../../../crates/driver/src/device/metal/supervisor.rs>) conserva a recusa de pressão quando o canal de autorização do trabalhador é fechado. Essa medição identifica a causa na sonda. Não recupera retroativamente a leitura de cada autorização das duas primeiras coletas.

Com disponibilidade de 70% no início da sonda `room`, o mesmo supervisor concluiu 64 chamadas instrumentadas consecutivas iguais ao vetor comum. O programa, a entrada e os limites permaneceram inalterados. A prova integral voltou a iniciar pelo modo comum em pasta nova.

## Custo local dos futuros

O processo diagnóstico levou 94682389083 ns. Os intervalos abaixo estão em nanossegundos. Cada grupo reúne as larguras na ordem do plano e identifica população, dias e concentração. A primeira observação fica separada. A mediana e o p95 por posto superior usam as demais. Um traço indica ausência de amostra aplicável.

### Operações do consumidor

| Operação | N | Primeira | N restante | Mediana | p95 |
| --- | --- | --- | --- | --- | --- |
| setup (0, 0, na) | 36 | 213604876 | 35 | 2259317250 | 4188497458 |
| restore (0, 0, na) | 6 | 232227917 | 5 | 299825333 | 314310000 |
| advance (100, 15, dispersed) | 6 | 31399167 | 5 | 46626625 | 59944708 |
| restart (0, 0, na) | 6 | 3878831959 | 5 | 4224075084 | 4456573041 |
| query (0, 0, na) | 6 | 49669833 | 5 | 30669750 | 54926792 |
| pause (0, 0, na) | 6 | 152030292 | 5 | 161984291 | 166891583 |
| resume (0, 0, na) | 3 | 409032792 | 2 | 425682833,5 | 481035792 |
| physical (0, 0, na) | 9 | 187072000 | 8 | 195778458,5 | 346031917 |
| scale (100, 30, dispersed) | 3 | 280749333 | 2 | 297727375 | 321455250 |
| scale (300, 30, dispersed) | 3 | 324288833 | 2 | 296834666,5 | 307505417 |
| scale (100, 30, fair) | 3 | 317599500 | 2 | 292190458,5 | 314787625 |
| scale (100, 15, dispersed) | 3 | 319784042 | 2 | 281853312,5 | 297559750 |

Os intervalos abrangem a chamada completa. Para `setup`, somente a soma dos despachos foi medida. A abertura do processo filho integra a retomada. O custo da instrumentação faz parte das amostras.

### Intervalos de cada despacho

| Intervalo | Primeiro | N restante | Mediana | p95 |
| --- | --- | --- | --- | --- |
| Supervisor | 55605584 | 1970 | 50737500,5 | 58397167 |
| Admissão exclusiva | 220458 | 1970 | 69542 | 114250 |
| Cópia do pedido | 1667 | 1970 | 1000 | 20417 |
| Envio | 6875 | 1970 | 3041 | 3577750 |
| Recepção | 104458 | 1970 | 10417 | 165583 |

### Somas por grupo

| Operação | Despachos | Supervisor | Admissão exclusiva | Cópia do pedido | Envio | Recepção |
| --- | --- | --- | --- | --- | --- | --- |
| setup (0, 0, na) | 1248 | 60026727811 | 92619194 | 2463052 | 188273852 | 41394041 |
| restore (0, 0, na) | 36 | 1647831210 | 2484164 | 360128 | 49355120 | 4547336 |
| advance (100, 15, dispersed) | 6 | 266413542 | 514167 | 166165 | 25001958 | 1471706 |
| restart (0, 0, na) | 522 | 24539027756 | 38439786 | 1632501 | 73609325 | 15856913 |
| query (0, 0, na) | 6 | 237317459 | 448543 | 6751 | 17335 | 58834 |
| pause (0, 0, na) | 18 | 869250043 | 2065500 | 24291 | 58250 | 185999 |
| resume (0, 0, na) | 27 | 1258108044 | 1790334 | 26332 | 91252 | 484503 |
| physical (0, 0, na) | 36 | 1633712248 | 2700036 | 38499 | 101748 | 561877 |
| scale (100, 30, dispersed) | 18 | 865097210 | 1258293 | 137625 | 23379248 | 2249914 |
| scale (300, 30, dispersed) | 18 | 887587584 | 1212167 | 1432750 | 29035000 | 5130121 |
| scale (100, 30, fair) | 18 | 891186001 | 1260040 | 147665 | 23519752 | 2499877 |
| scale (100, 15, dispersed) | 18 | 874854750 | 1432790 | 159584 | 23542960 | 2916710 |

O supervisor inclui o processo do executor até o retorno. A admissão mede o acesso ao bloqueio exclusivo sem espera. A cópia mede o empacotamento no host. Envio e recepção incluem esperas nos canais. A fila interna do Metal e o custo isolado de cópia na GPU permanecem desconhecidos.

### Memória unificada em bytes

| Operação | Alocações | Linhas | Pedido total | Reserva | Vivo | Base + reserva | Dispositivo | Variação | Margem | RSS |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| setup (0, 0, na) | 1248 | 5703 | 67958784 | 1228800 | 1228800 | 1622016 | 1622016 | 1228800 | 12883279872 | 57982976 |
| restore (0, 0, na) | 36 | 1224 | 14856192 | 1228800 | 1228800 | 1622016 | 1622016 | 1228800 | 12883279872 | 57950208 |
| advance (100, 15, dispersed) | 6 | 600 | 7372800 | 1228800 | 1228800 | 1622016 | 1622016 | 1228800 | 12883279872 | 57999360 |
| restart (0, 0, na) | 522 | 2304 | 27635712 | 1228800 | 1228800 | 1622016 | 1622016 | 1228800 | 12883279872 | 30818304 |
| query (0, 0, na) | 6 | 6 | 73728 | 16384 | 12288 | 409600 | 393216 | 0 | 12884508672 | 54099968 |
| pause (0, 0, na) | 18 | 18 | 221184 | 16384 | 12288 | 409600 | 393216 | 0 | 12884508672 | 54198272 |
| resume (0, 0, na) | 27 | 27 | 301056 | 16384 | 12288 | 409600 | 393216 | 0 | 12884508672 | 54099968 |
| physical (0, 0, na) | 36 | 36 | 411648 | 16384 | 12288 | 409600 | 393216 | 0 | 12884508672 | 54149120 |
| scale (100, 30, dispersed) | 18 | 612 | 7428096 | 1228800 | 1228800 | 1622016 | 1622016 | 1228800 | 12883279872 | 54214656 |
| scale (300, 30, dispersed) | 18 | 1812 | 22173696 | 3686400 | 3686400 | 4079616 | 4079616 | 3686400 | 12880822272 | 65175552 |
| scale (100, 30, fair) | 18 | 612 | 7428096 | 1228800 | 1228800 | 1622016 | 1622016 | 1228800 | 12883279872 | 57950208 |
| scale (100, 15, dispersed) | 18 | 612 | 7428096 | 1228800 | 1228800 | 1622016 | 1622016 | 1228800 | 12883279872 | 57950208 |

A passagem de margens registrou uma alocação por despacho e a volta à base. Pedido total é volume acumulado. Reserva, buffer vivo, base mais reserva, uso do dispositivo, variação e RSS são máximos por grupo. A margem é o menor valor observado. Os sensores amostram as etapas do protocolo.

### Escala em ordem de execução

| Amostra | Largura | Pessoas | Dias | Concentração | ns | Eventos | Arquivo | Crescimento | s simulados/s | Eventos/s | B/evento |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| advance | 64 | 100 | 15 | dispersed | 31399167 | 1500 | 0 | — | 41274980,32 | 47771,968 | — |
| advance | 64 | 100 | 15 | dispersed | 31448584 | 1500 | 0 | — | 41210122,529 | 47696,901 | — |
| scale | 64 | 100 | 30 | dispersed | 280749333 | 3000 | 300096 | 150000 | 9232435,113 | 10685,689 | 100,032 |
| scale | 64 | 300 | 30 | dispersed | 324288833 | 9000 | 900096 | — | 7992874,673 | 27753,037 | 100,011 |
| scale | 64 | 100 | 30 | fair | 317599500 | 3000 | 300096 | — | 8161221,916 | 9445,859 | 100,032 |
| scale | 64 | 100 | 15 | dispersed | 319784042 | 1500 | 150096 | — | 4052735,064 | 4690,666 | 100,064 |
| advance | 128 | 100 | 15 | dispersed | 46626625 | 1500 | 0 | — | 27795277,913 | 32170,461 | — |
| advance | 128 | 100 | 15 | dispersed | 59944708 | 1500 | 0 | — | 21619923,48 | 25023,06 | — |
| scale | 128 | 100 | 30 | dispersed | 321455250 | 3000 | 300096 | 150000 | 8063330,744 | 9332,559 | 100,032 |
| scale | 128 | 300 | 30 | dispersed | 307505417 | 9000 | 900096 | — | 8429119,803 | 29267,777 | 100,011 |
| scale | 128 | 100 | 30 | fair | 314787625 | 3000 | 300096 | — | 8234122,927 | 9530,235 | 100,032 |
| scale | 128 | 100 | 15 | dispersed | 297559750 | 1500 | 150096 | — | 4355427,775 | 5041,004 | 100,064 |
| advance | 256 | 100 | 15 | dispersed | 57207833 | 1500 | 0 | — | 22654240,373 | 26220,186 | — |
| advance | 256 | 100 | 15 | dispersed | 45436458 | 1500 | 0 | — | 28523350,126 | 33013,137 | — |
| scale | 256 | 100 | 30 | dispersed | 273999500 | 3000 | 300096 | 150000 | 9459871,277 | 10948,925 | 100,032 |
| scale | 256 | 300 | 30 | dispersed | 286163916 | 9000 | 900096 | — | 9057745,771 | 31450,506 | 100,011 |
| scale | 256 | 100 | 30 | fair | 269593292 | 3000 | 300096 | — | 9614482,544 | 11127,873 | 100,032 |
| scale | 256 | 100 | 15 | dispersed | 266146875 | 1500 | 150096 | — | 4869491,705 | 5635,986 | 100,064 |

Arquivo e crescimento estão em bytes. O crescimento compara a menor duração positiva da mesma operação, largura, população e concentração. As taxas usam o tempo da própria operação completa. Os eventos e os tamanhos pertencem à receita conferida pelo consumidor.

## Prova física

O Apple M1 de 16 GiB executou 1.971 despachos e 13.566 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_history_v1` | 333 | 333 | 1 | 2.048 |
| `hc_society_v1` | 1.638 | 13.233 | 300 | 3.686.400 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 95.717.825 | Saída de referência |
| Instrumentado | 99.653.216 | Validação de shaders ativa a cada despacho |
| Balanço | 84.655.867 | Nenhum objeto próprio pendente |
| Medição | 87.485.070 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 65.175.552 bytes nas autorizações. A menor estimativa de memória disponível foi de 12.101.070.356 bytes. O dispositivo indicou um pico de 4.079.616 bytes e margem mínima de 12.880.822.272 bytes. O maior buffer vivo ocupou 3.686.400 bytes. A variação máxima foi de 3.686.400 bytes para uma reserva de até 3.686.400 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 1.336 µs e a última autorização chegou em até 432.157 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 374.935 | 1.970 | 3.622,5 | 4.140 |
| Contexto e pipeline, de 1 a 2 | 55.432 | 1.970 | 21.527 | 24.249 |
| Preparo do buffer e codificação, de 2 a 3 | 553 | 1.970 | 287 | 374 |
| Submissão até conclusão | 562 | 1.970 | 521 | 682 |
| Envio até a autorização 5 | 432.157 | 1.970 | 26.478 | 29.145 |
| Retorno de HCS1, de 96 a 5 | 262 | 1.637 | 42 | 225 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 28 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-16.txt>) tem SHA-256 `d882e6797f9c9127055cd950ce3bac2da6248a21090bcf626750b4bbcd52e2c7`. A saída de referência tem SHA-256 `693c4dac9f27d515824ddd317734e75629c45c6b07e38ee2d953069f1080bb61`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/futures.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh futures "$destino" 32fcd0633bec04c44216d7f48e22ed34920bddf0
python3 -B scripts/metal/record.py futures "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
