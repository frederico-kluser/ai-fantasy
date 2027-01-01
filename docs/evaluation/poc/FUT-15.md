# FUT-15

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_staging.rs>) executou a [ficha FUT-15](<../../engineering/society-dag.md#fut-15>) na revisão `cf2ee01d6e8e14fd6b8dfc6ee6741369b2428271`, sobre a base `083b18c8968429176c03b4b780df981d2b0c24eb`. A árvore ensaiada foi `3de99233db45f46678d777e67b548361c04b4eae`.

A [encenação externa](<../../engineering/native-staging.md>) usa o programa 15 de HCS1. Cada captura resolve o turno pelo programa 10 e, quando há voz, calcula os canais no programa 3. Um consumidor falso escolhe frases parametrizadas sem rede, modelo ou relógio real.

- T1 · A proposta tipada pediu 90 unidades monetárias com vencimento no segundo 1.200. A execução sem encenação, duas formulações diferentes e a falha simulada preservaram o próximo ato, o acordo imutável e os bytes da continuação. Nenhuma apresentação alterou o corte do pedido.
- T2 · A pergunta de Ana teve Maria, ID zero, como destinatária e João, ID 99, como assunto. A projeção se manteve após a adulteração de uma cópia do turno. Trocas de sujeito, alvo, principal, prazo, fato, revisão, perspectiva, idioma e estilo falharam. Texto vazio, rótulo excessivo ou instruções externas levaram à frase pronta.
- T3 · Os ouvintes diretos obtiveram somente o canal com tom. João recebeu um fragmento e o consumidor mostrou um murmúrio. Ausência e silêncio não produziram pacote. O reenvio preservou a primeira escolha. A entrega em 40 cumpriu o prazo e a entrega em 41 usou a alternativa permitida. Respostas de outro ramo ou observador não substituíram uma frase existente. Português formal, inglês e português coloquial ocuparam entradas independentes.

## Limites da encenação

A autorização e a identidade da revisão dependem do coordenador de confiança. A página separada de apresentação admite até 32 contextos e ocupa no máximo 1.158 palavras de entrada. As tentativas normalizadas são privadas. O jogo controla o vocabulário e resolve nomes, números e datas em campos próprios. A prova usa dois rótulos de catálogo e demonstra o pedido de crédito. A interface não aceita prosa arbitrária para exibição ou comandos financeiros.

## Prova física

O Apple M1 de 16 GiB executou 255 despachos e 255 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_society_v1` | 255 | 255 | 1 | 12.288 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 10.447.801 | Saída de referência |
| Instrumentado | 13.499.995 | Validação de shaders ativa a cada despacho |
| Balanço | 9.578.665 | Nenhum objeto próprio pendente |
| Medição | 9.181.551 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 22.364.160 bytes nas autorizações. A menor estimativa de memória disponível foi de 13.819.057.274 bytes. O dispositivo indicou um pico de 393.216 bytes e margem mínima de 12.884.508.672 bytes. O maior buffer vivo ocupou 12.288 bytes. A variação máxima foi de 0 bytes para uma reserva de até 16.384 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 760 µs e a última autorização chegou em até 417.611 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 361.336 | 254 | 3.348 | 3.762 |
| Contexto e pipeline, de 1 a 2 | 53.972 | 254 | 20.711 | 23.043 |
| Preparo do buffer e codificação, de 2 a 3 | 677 | 254 | 281,5 | 306 |
| Submissão até conclusão | 760 | 254 | 518,5 | 678 |
| Retorno de HCS1, de 96 a 5 | 107 | 254 | 39 | 48 |
| Envio até a autorização 5 | 417.611 | 254 | 25.324,5 | 27.607 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 22 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-15.txt>) tem SHA-256 `51b2f411cea00e94f8c86b23e049982f1611911f711e66751924e0ec0e03c141`. A saída de referência tem SHA-256 `1dab5ab8de81702974040b0346017dfe4a36a44536166d4edb9f0d091052da60`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/staging.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh staging "$destino" 083b18c8968429176c03b4b780df981d2b0c24eb
python3 -B scripts/metal/record.py staging "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
