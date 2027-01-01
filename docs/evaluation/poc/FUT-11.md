# FUT-11

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_loans.rs>) executou a [ficha FUT-11](<../../engineering/society-dag.md#fut-11>) na revisão `e756ee78e8001640c9c5d67a474a743e7ee7ed74`, sobre a base `17a315685c3187bfb643cdca2738864d037ce4b5`. A árvore ensaiada foi `ddc862e209e2bf3f01d2b83578c82244324cda14`.

O [contrato de crédito e a opinião privada](<../../engineering/native-loans.md>) usam o programa 11 de HCS1. O consumidor liga o acordo ouvido pelos dois participantes da conversa aos comprovantes de uma compra financiada, com a porção retirada no segundo 112.

- T1 · A promessa de cinco moedas manteve direito e dívida em zero e os caixas do comprador, vendedor e empregador em dois, dez e oito. A operação de pagamento da compra, usada como se fosse o recibo de retirada, perdeu a validação. A retirada confirmada abriu direito e dívida de cinco juntos. Uma segunda transferência da mesma venda foi recusada.
- T2 · Pagar duas moedas deixou três em cada lado. No segundo 300 faltou caixa. O salário no segundo 301 permitiu liquidar no segundo 302. A mora histórica ficou em 301. Reenviar a quitação e o primeiro pagamento devolveu os recibos originais. Trocar o valor mantendo o ID perdeu a validação. Em outra continuação uma prorrogação bilateral até 450 preservou o histórico sem transferir dinheiro. A revisão antiga e o terceiro sem mandato foram recusados.
- A partir do mesmo corte, o salário de três no segundo 299 permitiu ao devedor escolher a quitação no limite de 300. Sem salário, a GPU adiou. Proteger uma moeda para outra obrigação também levou ao adiamento mesmo após receber o salário.
- T3 · Com confiança estável de −2.000, a notícia de mora levou o perfil revisável a −3.200. A justificativa entregue apenas ao credor substituiu −1.200 por −300. A diferença de +900 levou a −2.300 e à disposição de oferecer crédito. O controle do piloto ficou em −5.000 e a vizinha sem explicação ficou em −3.200. Repetir a justificativa aplicou zero. O perdão e o reconhecimento posterior de reparação conservaram o saldo financeiro de cinco. O acumulador de −10.700, exibido como −10.000, passou a −9.800 com a mesma correção.

## Limites da avaliação

Um acordo por venda de uma unidade, três contas individuais distintas, um comando financeiro por segundo e até 64 operações por diário. O coordenador arquiva o livro anterior na transferência e autoriza salários confirmados pelo trabalho. A avaliação privada cobre uma proposição por direção e usa somente mensagens recebidas. O perfil revisável e o controle são calculados em paralelo, sem acumular as duas penalidades.

## Prova física

O Apple M1 de 16 GiB executou 210 despachos e 210 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_history_v1` | 3 | 3 | 1 | 2.048 |
| `hc_society_v1` | 207 | 207 | 1 | 12.288 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 8.185.433 | Saída de referência |
| Instrumentado | 9.667.782 | Validação de shaders ativa a cada despacho |
| Balanço | 9.282.214 | Nenhum objeto próprio pendente |
| Medição | 7.832.950 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 22.462.464 bytes nas autorizações. A menor estimativa de memória disponível foi de 13.819.057.274 bytes. O dispositivo indicou um pico de 393.216 bytes e margem mínima de 12.884.508.672 bytes. O maior buffer vivo ocupou 12.288 bytes. A variação máxima foi de 0 bytes para uma reserva de até 16.384 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 698 µs e a última autorização chegou em até 414.936 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 358.985 | 209 | 3.385 | 3.777 |
| Contexto e pipeline, de 1 a 2 | 54.260 | 209 | 20.850 | 23.144 |
| Preparo do buffer e codificação, de 2 a 3 | 482 | 209 | 291 | 306 |
| Submissão até conclusão | 548 | 209 | 518 | 681 |
| Retorno de HCS1, de 96 a 5 | 88 | 206 | 40 | 46 |
| Envio até a autorização 5 | 414.936 | 209 | 25.463 | 27.805 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 23 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-11.txt>) tem SHA-256 `458a6511b4ed92dc86118bcabbb2aa5e338767d30042ed40b95b1ebb9b3023b1`. A saída de referência tem SHA-256 `0d235125098b80e5b1a01269db5b2ed3513bf928f8d1a5594f511e30606a8ad9`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/loans.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh loans "$destino" 17a315685c3187bfb643cdca2738864d037ce4b5
python3 -B scripts/metal/record.py loans "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
