# FUT-04

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_routines.rs>) executou a [ficha FUT-04](<../../engineering/society-dag.md#fut-04>) na revisão `cf3ca9510c258b695e92b58c58fd860decfd3e0e`, sobre a base `e94a5a92cd149d5a99233e82806676ec73bf2875`. A árvore ensaiada foi `bc685880e2a9251ef0f5165cddd36be8bcbe0093`.

As [rotinas](<../../engineering/native-routines.md>) usam o programa 4 de HCS1 junto da ocupação, das rotas dirigidas, do relógio e da produção. O corte da moradora 7 preserva os dois vínculos de parentesco e uma compra a crédito feita no dia 3.

- T1 · As tabelas fornecidas e o mapa gerado permaneceram iguais. Na janela de 86.400 segundos, a crise admitiu 100 moradores com déficit de 40 porções. O cenário com 99 vagas informou uma cama em falta. Na casa 8 moram 6, 7 e 8, sem procuração automática.
- T2 · A GPU recusou a jornada sem insumos e o encerramento retroativo. O primeiro turno consumiu três unidades, produziu uma porção e pagou 240. Com e sem o segundo salário, o caixa ficou em 490 e 250. Ambos os ramos conservaram a dívida de 300 e a visita anterior. Fome alta levou Ana a ficar em casa e a chegada no fim exclusivo da janela impediu o trabalho.
- T3 · Com a semente 91, o evento 3 levou Ana à praça 77 em busca de emprego após a demissão. No ramo com trabalho chegou ao posto 42 e encontrou a pessoa 2 no segundo 367350. A palavra da escolha e o sorteio do relógio coincidiram. A tentativa de convivência sem outra presença terminou sem encontro.

## Limites da rotina

Cada continuação reúne uma trabalhadora, um posto serial, oito vínculos adicionais, uma compra anterior e até 64 viagens completas. A GPU compara uma presença local por viagem. A rotina depende de caminhos nos dois sentidos, não confere uma nova contratação e preserva a quitação para o domínio comercial. O registro de presença omite a demissão. O contato físico não entrega uma notícia. A divulgação depende do canal de percepção.

A validação de abertura compara o estoque da oficina com a quantidade e o local publicados na ocupação. Os testes de transporte reproduziram e corrigiram a aceitação de porções já distribuídas e da troca do local de abastecimento.

## Prova física

O Apple M1 de 16 GiB executou 183 despachos e 183 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_history_v1` | 150 | 150 | 1 | 2.048 |
| `hc_society_v1` | 33 | 33 | 1 | 12.288 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 7.441.599 | Saída de referência |
| Instrumentado | 7.923.573 | Validação de shaders ativa a cada despacho |
| Balanço | 7.353.751 | Nenhum objeto próprio pendente |
| Medição | 7.313.688 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 22.085.632 bytes nas autorizações. A menor estimativa de memória disponível foi de 12.444.667.740 bytes. O dispositivo indicou um pico de 393.216 bytes e margem mínima de 12.884.508.672 bytes. O maior buffer vivo ocupou 12.288 bytes. A variação máxima foi de 0 bytes para uma reserva de até 16.384 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 738 µs e a última autorização chegou em até 421.293 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 362.295 | 182 | 3.372 | 3.782 |
| Contexto e pipeline, de 1 a 2 | 57.041 | 182 | 20.789 | 23.240 |
| Preparo do buffer e codificação, de 2 a 3 | 565 | 182 | 292 | 313 |
| Submissão até conclusão | 738 | 182 | 517 | 669 |
| Envio até a autorização 5 | 421.293 | 182 | 25.396,5 | 27.981 |
| Retorno de HCS1, de 96 a 5 | 44 | 32 | 42 | 53 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 16 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-04.txt>) tem SHA-256 `771a81b14a89ed470470599a31526b4efc951e1d38bef7e05b4c90dd2e98543e`. A saída de referência tem SHA-256 `0548f4418bdb4e1c019e1675aabfce554b644f3ecf592d8d461712716429b076`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/routines.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh routines "$destino" e94a5a92cd149d5a99233e82806676ec73bf2875
python3 -B scripts/metal/record.py routines "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
