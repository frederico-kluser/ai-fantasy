# FUT-06

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_appraisal.rs>) executou a [ficha FUT-06](<../../engineering/society-dag.md#fut-06>) na revisão `c4bfbdd30f5b2a30dd27f00109b7d88554ed8430`, sobre a base `0b1973a34abb41309f3eca2cd9a2d5e786ff493f`. A árvore ensaiada foi `ce5dbe272c2c96ae1cca8f2cc718276a989f0101`.

A [avaliação privada](<../../engineering/native-appraisal.md>) usa o programa 6 de HCS1. Uma visita ao mercado produziu três recibos da biografia. Cada memória entregou a percepção da sua pessoa à avaliação. A terceira desconhecia o autor. No mesmo segundo, em fase posterior, a GPU resolveu uma pergunta de Ana e os canais de escuta de quatro participantes.

- T1 · A perda de 6.000 com fidelidade 8.000 deu força 4.800. A culpa de Ana somou 5.000 com a base. A atribuição externa de 7.500 produziu 3.600 de raiva no irmão. A caixa percebeu risco e sentiu 3.600 de medo. As provas de contribuição cobriram os dez canais.
- T2 · Duas ofensas e um reparo ocorreram no mesmo segundo. A raiva atingiu 8.000 após a soma assinada, passou por 7.419, caiu a 4.500 na meia-vida e retornou à base de 1.000. Restaurar o diário intermediário preservou a reação e os bytes da continuação direta. Um arquivo adulterado foi recusado.
- T3 · O ouvinte direto percebeu tensão no limiar de 5.000 e calma com 4.999. O fragmento e a ausência de escuta não revelaram sinal. O reenvio de um recibo ou exercício preservou a janela de 29 práticas qualificadas. Com 30, o traço estável permaneceu em zero no mesmo dia e no intervalo de 86.399 segundos. Ao completar 86.400 segundos entre as práticas qualificadas extremas, o fechamento diário consolidou 500 pontos.

## Limites da avaliação

A receita fornece a interpretação da visita como recusa de crédito. O encontro que confirma a audibilidade é uma pergunta posterior. O diagnóstico numérico pertence ao coordenador. O observador autorizado recebe apenas o sinal de tensão ou calma. O diário privado HCA1 admite até 64 recebimentos por pessoa e os exercícios afetam o eixo de autocontrole. Relato indireto, fidelidade abaixo de 10.000 ou peso insuficiente para uma taxa positiva impedem a prática.

## Prova física

O Apple M1 de 16 GiB executou 150 despachos e 159 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_history_v1` | 51 | 60 | 4 | 8.192 |
| `hc_society_v1` | 99 | 99 | 1 | 12.288 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 6.784.721 | Saída de referência |
| Instrumentado | 7.883.281 | Validação de shaders ativa a cada despacho |
| Balanço | 5.805.314 | Nenhum objeto próprio pendente |
| Medição | 6.155.256 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 22.413.312 bytes nas autorizações. A menor estimativa de memória disponível foi de 12.960.063.815 bytes. O dispositivo indicou um pico de 393.216 bytes e margem mínima de 12.884.508.672 bytes. O maior buffer vivo ocupou 12.288 bytes. A variação máxima foi de 0 bytes para uma reserva de até 16.384 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 1.663 µs e a última autorização chegou em até 421.303 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 367.262 | 149 | 3.399 | 3.804 |
| Contexto e pipeline, de 1 a 2 | 52.388 | 149 | 20.927 | 23.441 |
| Preparo do buffer e codificação, de 2 a 3 | 502 | 149 | 294 | 316 |
| Submissão até conclusão | 553 | 149 | 667 | 1.510 |
| Envio até a autorização 5 | 421.303 | 149 | 25.942 | 28.503 |
| Retorno de HCS1, de 96 a 5 | 51 | 98 | 40 | 44 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 18 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-06.txt>) tem SHA-256 `6bdfc3939155c7d563ffc785c8c2e17610abc509c3b2b07578f74bc3d9459c4b`. A saída de referência tem SHA-256 `9aebd875d7563785155f70039770e36650421bd6fa96da7f9b35d39f3d5944af`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/appraisal.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh appraisal "$destino" 0b1973a34abb41309f3eca2cd9a2d5e786ff493f
python3 -B scripts/metal/record.py appraisal "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
