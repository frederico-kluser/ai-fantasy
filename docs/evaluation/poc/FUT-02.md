# FUT-02

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_biography.rs>) executou a [ficha FUT-02](<../../engineering/society-dag.md#fut-02>) na revisão `12cacd91fa6aeefcaa0b1325e2346e592f345a35`, sobre a base `8189aa9470f0cba1ff7691eb40735b7be7761b8e`. A árvore ensaiada foi `f664ffc2cbf47ba542f0cf4bffc014197f666c09`.

A [biografia](<../../engineering/native-biography.md>) vincula a contratação ao evento confirmado pelo relógio. O programa 2 de HCS1 constrói referências na GPU, limita cada perspectiva aos campos já recebidos e só então pagina a resposta. O ensaio usou a semente 91.

- T1 · A contratação 12 apareceu uma vez para a pessoa 7, o empregador 8 e a padaria 55. O par invertido não retornou a contratação. No limite da mudança de lugar, a permanência válida foi a do local 42. Uma causa futura foi recusada sem alterar a revisão.
- T2 · Na perspectiva da testemunha 9 havia uma permanência no dia 7 e duas entradas no dia 8. A notícia preservou o sigilo do salário e do empregador. Um leitor sem recibos não recebeu entradas ou cursor.
- T3 · Dois ramos no dia 5 conservaram o evento pendente 99. As três páginas reapareceram na ordem esperada após consultas intercaladas. Os cursores respeitaram o ramo, o leitor, o filtro e a revisão. O avanço até o dia 8 coincidiu nos diários e um processo filho reproduziu os bytes do ramo reaberto.

## Limites do arquivo

O HCB1 admite até 64 fatos e 64 recibos por raiz, com permanência e contratação, dois papéis pessoais, uma organização e uma causa por fato. O HCJ1 conserva 16 eventos simultâneos. A reabertura cobre a biografia, o relógio e as referências. A retomada de cena a frio permanece em [DT-05](<../../planning/technical-debt.md>).

## Tentativa anterior

A primeira passagem comum concluiu os 183 despachos. No modo instrumentado a sequência parou no despacho 64, o terceiro da largura 128, com `Dispatch` no trabalhador e `Device(Transport(Worker))` no consumidor. Os 63 despachos anteriores tinham confirmação. O supervisor leu 66% de disponibilidade antes e depois do modo. O registro não distingue perda de autorização de outra falha de despacho. O anexo preserva essa tentativa.

A disponibilidade permaneceu em 66% durante 114 amostras. Uma cópia de diagnóstico registrou cada autorização, usando o mesmo trabalhador e conferindo as saídas com a validação de shaders ligada. O diagnóstico completou os 183 despachos com 870 autorizações e pelo menos 10898479513 bytes disponíveis. Não reproduziu a falha. O ensaio integral seguinte retomou os binários da revisão original, manteve as mesmas regras de admissão e acrescentou um observador externo da pressão. O diagnóstico está separado das medições oficiais.

## Prova física

O Apple M1 de 16 GiB executou 183 despachos e 183 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_history_v1` | 45 | 45 | 1 | 2.048 |
| `hc_society_v1` | 138 | 138 | 1 | 12.288 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 8.057.776 | Saída de referência |
| Instrumentado | 9.396.546 | Validação de shaders ativa a cada despacho |
| Balanço | 7.742.282 | Nenhum objeto próprio pendente |
| Medição | 7.143.792 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 22.478.848 bytes nas autorizações. A menor estimativa de memória disponível foi de 11.929.271.664 bytes. O dispositivo indicou um pico de 393.216 bytes e margem mínima de 12.884.508.672 bytes. O maior buffer vivo ocupou 12.288 bytes. A variação máxima foi de 0 bytes para uma reserva de até 16.384 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 718 µs e a última autorização chegou em até 428.651 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 366.872 | 182 | 3.370,5 | 3.799 |
| Contexto e pipeline, de 1 a 2 | 59.902 | 182 | 20.878 | 23.277 |
| Preparo do buffer e codificação, de 2 a 3 | 519 | 182 | 296 | 317 |
| Submissão até conclusão | 718 | 182 | 519 | 671 |
| Envio até a autorização 5 | 428.651 | 182 | 25.486 | 27.836 |
| Retorno de HCS1, de 96 a 5 | 56 | 137 | 41 | 49 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 14 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-02.txt>) tem SHA-256 `5a93a86392488e4b6b2fb05d7e82b1b8bca34ec051e716f7c519ae922e327104`. A saída de referência tem SHA-256 `e2d5f4114b39184d6c3cc70562bb405857404368ae830af8f08919b11206f966`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/biography.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh biography "$destino" 8189aa9470f0cba1ff7691eb40735b7be7761b8e
python3 -B scripts/metal/record.py biography "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
