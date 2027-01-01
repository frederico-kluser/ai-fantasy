# FUT-09

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_prices.rs>) executou a [ficha FUT-09](<../../engineering/society-dag.md#fut-09>) na revisão `ac98a0bb7c8cb91d09f2a0d6eeb906ac0e8499f6`, sobre a base `f1e7121c15f94d263fdcdc1d153baa090742f089`. A árvore ensaiada foi `7edcc53bac805a8c061edbd9a536d709a449da17`.

O [registro privado de preços](<../../engineering/native-prices.md>) usa o programa 9 de HCS1. O consumidor compara duas políticas para os mesmos dois compradores em aberturas independentes. Cada abertura usa oito moedas do comprador, dez do vendedor, um pão anunciado a cinco, custo de uma moeda, mapa de um lugar e semente 91 na agenda. A retirada depende do serviço autorizado no objetivo de refeição e da resolução do evento no livro de compra.

- T1 · Para o mesmo pão, as expectativas de 700 e 100 centésimos produziram lances de sete e uma moeda. A inversão e a repetição mantiveram as respostas individuais. Sem informação não houve lance. A primeira cotação percebida iniciou a estimativa em 500. Urgência, viagem, mandato e bloqueio de caixa mudaram separadamente o limite de sete para oito, seis, três e duas moedas.
- T2 · A loja fechada preservou a ausência de cotação. O anúncio a cinco manteve a expectativa de 700. Uma tentativa sem acordo ampliou a incerteza de 200 para 300. O acordo a quatro e a reserva ainda não registraram venda. O pagamento 31 da oferta 10, revisão 4, no segundo 111 levou a estimativa a 625, a incerteza ao piso de 175 e o próximo lance a seis. O diário reaberto reproduziu o corte e os bytes. A confiança caiu a 9.000 após mil segundos e chegou a zero sem apagar a lembrança.
- T3 · Com os mesmos perfis, o controle fixo produziu lances de cinco e cinco, amplitude zero, nenhuma recusa e duas refeições. O adaptativo produziu sete e um, amplitude seis, uma recusa e uma refeição paga a quatro. Em cada política as duas aberturas conservaram 36 moedas e duas porções, contando o consumo. A fome passou de 8.000 para 6.800 somente após comer.

## Limites do ensaio

A formação do preço compara um comprador e um vendedor por tentativa. O livro de retirada mantém a prioridade e a reserva dos recursos. O coordenador conserva a autorização das percepções, o produto de cada lote, a autenticidade dos diários e o isolamento das histórias. Cada chave admite uma transição por segundo e até 79 comandos. O pagamento vem logo após o acordo na história da expectativa. Esta amostra mostra uma diferença de consumo em duas ofertas independentes. Não mede convergência.

## Prova física

O Apple M1 de 16 GiB executou 285 despachos e 285 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_history_v1` | 12 | 12 | 1 | 2.048 |
| `hc_society_v1` | 273 | 273 | 1 | 12.288 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 11.071.356 | Saída de referência |
| Instrumentado | 12.279.349 | Validação de shaders ativa a cada despacho |
| Balanço | 10.052.956 | Nenhum objeto próprio pendente |
| Medição | 10.923.736 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 22.495.232 bytes nas autorizações. A menor estimativa de memória disponível foi de 13.819.057.274 bytes. O dispositivo indicou um pico de 393.216 bytes e margem mínima de 12.884.508.672 bytes. O maior buffer vivo ocupou 12.288 bytes. A variação máxima foi de 0 bytes para uma reserva de até 16.384 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 682 µs e a última autorização chegou em até 365.672 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 333.000 | 284 | 3.353,5 | 3.800 |
| Contexto e pipeline, de 1 a 2 | 31.193 | 284 | 20.782 | 23.361 |
| Preparo do buffer e codificação, de 2 a 3 | 379 | 284 | 281 | 309 |
| Submissão até conclusão | 535 | 284 | 514 | 668 |
| Retorno de HCS1, de 96 a 5 | 67 | 272 | 41 | 52 |
| Envio até a autorização 5 | 365.672 | 284 | 25.371,5 | 27.958 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 24 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-09.txt>) tem SHA-256 `ae2573a850712535cba3894f59d5920e3da874fbe520482445aebc817a6cf444`. A saída de referência tem SHA-256 `2570598c871368f25ed4c2c8d9b39be7b5771895616154d223ebea56374fb923`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/prices.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh prices "$destino" f1e7121c15f94d263fdcdc1d153baa090742f089
python3 -B scripts/metal/record.py prices "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
