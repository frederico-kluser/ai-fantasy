# FUT-14

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_stories.rs>) executou a [ficha FUT-14](<../../engineering/society-dag.md#fut-14>) na revisão `8cfe433bc8ed390c981922f6c557c66af9d38125`, sobre a base `f93e340af00db33728068d9ba4aa6c6444c81ad5`. A árvore ensaiada foi `3f465d7f6fcd956197a05362340e22d01a04b584`.

A [consulta de histórias](<../../engineering/native-stories.md>) cruza a perspectiva da biografia com uma rotina confirmada, uma compra financiada, as alegações privadas e uma resposta de conversa. O programa 14 de HCS1 recebe a projeção do índice de ator do programa 2.

- T1 · O credor ouviu o atraso no segundo 310. A revisão de −1.200 levou à recusa em 322. A consulta vinculou a resposta ao recibo 1 e à raiz da testemunha 1 no fato 60. Remover somente a citação eliminou a história causal. Repetir e inverter os comprovantes manteve um resultado. O relato contrário no segundo 330 produziu duas cadeias de alegações, com origens nos fatos 60 e 61. Uma semana depois, a resposta capturada foi um pedido de esclarecimento.
- T2 · No diagnóstico, a contratação ligou a trabalhadora 7 ao empregador 8 pelo evento 12. Antes da divulgação do empregador, o leitor 9 recebeu os mesmos quatro resultados com e sem o vínculo, inclusive ordem e texto. No segundo 500 apareceu o empregador, sem identificador técnico do evento. Voltar ao corte anterior ocultou o vínculo. O comprador recebeu somente dois resultados financeiros. O leitor externo recebeu zero.
- T3 · A promessa ainda não tinha saldo no segundo 111. A entrega no segundo 112 abriu cinco moedas. O pagamento parcial em 180 deixou três. O segundo 300 ainda admitia pagamento em dia e a mora apareceu em 301. A quitação em 350 deixou zero e retirou a situação de mora do corte atual. Repetir as consultas preservou os dois cortes, inclusive os bytes dos diários.

## Limites da avaliação

Um contrato, uma proposição percebida, até oito atos de resposta e 32 resultados por consulta. O coordenador autentica a perspectiva e a ancestralidade comum dos registros. A prova cobre dívida, atraso, recusa com referência e rumor contestado, com emprego como contexto. Não estabelece rivalidade por mera coincidência de lugar ou parentesco.

## Investigação da consulta no segundo 322

Na revisão `ebea2c1f022b85458b6b9a3a978eb6226e5ef47c`, o modo comum passou. O modo instrumentado parou no despacho 77 com largura 64. O consumidor recusou a projeção incompleta. Uma sonda com o mesmo supervisor imprimiu a saída antes da validação. No segundo 321 ambos os modos devolveram duas linhas de 42 palavras. No segundo 322 o modo comum devolveu três linhas e o instrumentado devolveu duas e as cinco primeiras palavras da terceira. Os anexos `first` e `inspect` preservam a falha.

A revisão seguinte completa primeiro as linhas autorizadas, verifica o tamanho, preenche o contexto de emprego e ordena na GPU. O teste local descarta integralmente uma resposta com as 89 palavras dessa forma. O consumidor físico também exige o mesmo emprego na recusa e na dívida. A causa interna da divergência do Metal permanece indeterminada.

Na revisão `d861662c174237ed62193027fc37698a7dda5535` o modo comum passou. O teste adicional interrompeu a validação instrumentada no mesmo despacho 77. As três linhas voltaram completas e ordenadas, mas faltou o emprego autorizado. A sonda `recheck` registrou o mesmo perfil e a mesma contratação na entrada dos dois modos, com contexto ausente na saída instrumentada já no segundo 321. A revisão seguinte busca uma única vez o vínculo da rotina pelo índice autorizado e aplica seu intervalo a cada linha. O teste passou a exigir o contexto também no corte 321.

## Prova física

O Apple M1 de 16 GiB executou 414 despachos e 414 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_history_v1` | 24 | 24 | 1 | 2.048 |
| `hc_society_v1` | 390 | 390 | 1 | 12.288 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 15.892.441 | Saída de referência |
| Instrumentado | 19.930.907 | Validação de shaders ativa a cada despacho |
| Balanço | 15.972.703 | Nenhum objeto próprio pendente |
| Medição | 14.880.267 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 22.740.992 bytes nas autorizações. A menor estimativa de memória disponível foi de 13.819.057.274 bytes. O dispositivo indicou um pico de 393.216 bytes e margem mínima de 12.884.508.672 bytes. O maior buffer vivo ocupou 12.288 bytes. A variação máxima foi de 0 bytes para uma reserva de até 16.384 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 717 µs e a última autorização chegou em até 427.867 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 375.508 | 413 | 3.394 | 3.770 |
| Contexto e pipeline, de 1 a 2 | 50.832 | 413 | 20.853 | 23.320 |
| Preparo do buffer e codificação, de 2 a 3 | 459 | 413 | 295 | 314 |
| Submissão até conclusão | 532 | 413 | 518 | 680 |
| Envio até a autorização 5 | 427.867 | 413 | 25.498 | 27.950 |
| Retorno de HCS1, de 96 a 5 | 57 | 389 | 40 | 50 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 27 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-14.txt>) tem SHA-256 `5a7353c62bd40eab7d13c753bbf5fb7303fe0f9345be8da6dc0b899abed72d25`. A saída de referência tem SHA-256 `dc7f78dbd92109cfc2bd1442d32538bab40ba8b7a6573f224927a3ee3650eca0`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/stories.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh stories "$destino" f93e340af00db33728068d9ba4aa6c6444c81ad5
python3 -B scripts/metal/record.py stories "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
