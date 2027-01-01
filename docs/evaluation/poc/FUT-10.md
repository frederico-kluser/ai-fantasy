# FUT-10

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_turns.rs>) executou a [ficha FUT-10](<../../engineering/society-dag.md#fut-10>) na revisão `e46cdcb7229133476a2732ea4819edc456459fc7`, sobre a base `b01d56e209fb8850ed067a9f9b4249b77a1b6318`. A árvore ensaiada foi `e57ff450e866375f49630fe0f3d681d53adcd28a`.

O [turno com vontades independentes](<../../engineering/native-turns.md>) usa o programa 10 de HCS1. A primeira pergunta incorpora uma reação do programa 6. Cada ato vocal passa pelo índice de escuta do programa 3. A mesma decisão reaparece na confirmação da GPU antes da publicação.

- T1 · Ana, ID 17, superou a iniciativa de João por 7.500 a 7.499. A pergunta no segundo 448 teve Maria, ID zero, como destinatária e João, ID 99, como assunto. A hostilidade de 600 incidiu no tom agressivo. Atribuir a reação a outro participante falhou sem alterar a continuação.
- T2 · A mesma proposta de 90 moedas foi emitida com João a oito, nove e dezessete metros. A oito ele interpretou agressividade sem conhecer o valor. A nove houve fragmento com palavra 1.933.661.086. A dezessete houve ausência. A indisposição de Maria em escutar e o afastamento físico impediram a reserva da resposta. Com oito atores e 100 presentes, o empate favoreceu o menor ID e uma testemunha externa recebeu a menção.
- T3 · João ouviu o pedido e interrompeu. Reabrir no segundo 454 preservou a referência ao fato 76. A nova oferta de 70 recebeu versão 2 e o aceite liberou a rotina. O acordo vinculou os fatos locais 76, 78 e 79 e o segundo 458. Os registros e bytes finais coincidiram com a continuação direta. Foram exercitados os seis tipos de resposta. A falta de escuta do aceite impediu o acordo. Uma saída bloqueou um novo pedido ao participante ausente.

## Limites dos turnos

Cada cena reserva uma resposta por vez, com uma a oito pessoas no elenco e até 100 no instantâneo acústico. A confirmação usa até 1.460 palavras de resposta. O passo local vale entre um e 3.600 segundos e o instante mundial precisa caber em 32 bits. A receita fornece lembranças, vínculos dirigidos e limites privados. O arquivo HCT1 depende da custódia do coordenador e da continuidade das entradas de cenário. O aceite social ainda requer validação econômica. A prova dispensa encenação e texto gerado.

## Prova física

O Apple M1 de 16 GiB executou 264 despachos e 264 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_society_v1` | 264 | 264 | 1 | 12.288 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 9.679.885 | Saída de referência |
| Instrumentado | 14.374.168 | Validação de shaders ativa a cada despacho |
| Balanço | 9.156.065 | Nenhum objeto próprio pendente |
| Medição | 10.703.785 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 22.446.080 bytes nas autorizações. A menor estimativa de memória disponível foi de 12.960.063.815 bytes. O dispositivo indicou um pico de 393.216 bytes e margem mínima de 12.884.508.672 bytes. O maior buffer vivo ocupou 12.288 bytes. A variação máxima foi de 0 bytes para uma reserva de até 16.384 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 4.148 µs e a última autorização chegou em até 431.418 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 373.795 | 263 | 3.403 | 3.829 |
| Contexto e pipeline, de 1 a 2 | 55.624 | 263 | 21.064 | 23.809 |
| Preparo do buffer e codificação, de 2 a 3 | 528 | 263 | 296 | 324 |
| Submissão até conclusão | 726 | 263 | 537 | 696 |
| Retorno de HCS1, de 96 a 5 | 90 | 263 | 40 | 50 |
| Envio até a autorização 5 | 431.418 | 263 | 25.803 | 29.275 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 20 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-10.txt>) tem SHA-256 `7ff1434044888b7d309e669c1218b98e986cda74d17ad916a101a332d6a7d520`. A saída de referência tem SHA-256 `81b298c09d4ae277c0338b9c7b747e32cfe057bcfd577de1ec79ba2462900ea4`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/turns.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh turns "$destino" b01d56e209fb8850ed067a9f9b4249b77a1b6318
python3 -B scripts/metal/record.py turns "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
