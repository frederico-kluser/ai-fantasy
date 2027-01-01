# FUT-01

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_agenda.rs>) executou a [ficha FUT-01](<../../engineering/society-dag.md#fut-01>) na revisão `bcf72df80ab202d4284e03015922aad35b545380`, sobre a base `b3fe2fdeb2c4a98551c8891a9d14851e0ab424cd`. A árvore ensaiada foi `bdbd80669360891e3b609d72a48b3823754c608c`.

A [agenda](<../../engineering/native-agenda.md>) usa o programa 1 de HCS1. O dispositivo reduz as propostas de todas as páginas antes de conceder um recurso. A semente do ensaio foi `0x5_0000_0007` e o cursor inicial ficou uma unidade abaixo de `u32::MAX`.

- T1 · Para cada tamanho de 0 a 16, o avanço até o segundo 5 e a divisão no segundo 3 reproduziram os cortes do relógio original, as decisões e o próximo bloco Philox. Foram 51 comparações por largura.
- T2 · As propostas 16 e 17 disputaram o recurso 7 no segundo 4, empatadas em prioridade e ator. A 16 venceu nas três ordens de entrada, inclusive após a rotação de 16 posições e a inversão. Os eventos 1 e 2 avançaram independentemente.
- T3 · Após a mudança da revisão da oferta 16 de 9 para 10, a 17 venceu com uma única autorização de 7. Voltar ao segundo 4 não gerou recibos. A tentativa 65 sem estoque no segundo 5 custou zero e permitiu nova decisão a partir do segundo 6.

## Limites da agenda

O consumidor fornece a nova tentativa. A liquidação pertence ao domínio de compras. O ensaio cobre 64 eventos por agenda e até 1.025 agendas independentes no maior lote. Uma agenda com 65 eventos falhou na validação de formato. A GPU recusou esgotamento do cursor, identidade duplicada, tempo invertido e esgotamento do segundo de retorno, preservando a origem.

A primeira preparação, em `8610f46129c2cda3400cb09dc9474de0964a754d`, parou durante a compilação do consumidor, antes da primeira submissão. A revisão apontou que usar o segundo do corte no recibo poderia deslocar o prazo ao pausar. Dois testes do leitor reproduziram a aceitação de um prazo deslocado e de uma tarifa trocada. A revisão ensaiada usa o segundo da disputa e confere ambos os campos. T1 também compara os recibos completos dos dois percursos.

A continuação da agenda ampliada é em memória. HCJ1 permanece limitado a 16 eventos e não armazena os novos recibos. Todos os concorrentes de uma disputa precisam chegar antes de fechar o instante.

## Prova física

O Apple M1 de 16 GiB executou 354 despachos e 3.705 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_history_v1` | 153 | 153 | 1 | 2.048 |
| `hc_society_v1` | 201 | 3.552 | 1.025 | 12.595.200 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 17.701.503 | Saída de referência |
| Instrumentado | 18.511.725 | Validação de shaders ativa a cada despacho |
| Balanço | 16.753.186 | Nenhum objeto próprio pendente |
| Medição | 17.836.295 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 99.942.400 bytes nas autorizações. A menor estimativa de memória disponível foi de 12.101.070.356 bytes. O dispositivo indicou um pico de 12.992.512 bytes e margem mínima de 12.871.909.376 bytes. O maior buffer vivo ocupou 12.599.296 bytes. A variação máxima foi de 12.599.296 bytes para uma reserva de até 12.599.296 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 5.975 µs e a última autorização chegou em até 354.312 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 322.283 | 353 | 3.441 | 4.821 |
| Contexto e pipeline, de 1 a 2 | 30.845 | 353 | 22.348 | 31.412 |
| Preparo do buffer e codificação, de 2 a 3 | 295 | 353 | 295 | 439 |
| Submissão até conclusão | 515 | 353 | 668 | 1.659 |
| Envio até a autorização 5 | 354.312 | 353 | 27.461 | 38.898 |
| Retorno de HCS1, de 96 a 5 | 48 | 200 | 41 | 116 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 13 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-01.txt>) tem SHA-256 `189f4bd747a5c91e1db44cbec3f8111318a3cf7ea72f6b7b77e51c6d2e8e822f`. A saída de referência tem SHA-256 `95e38aeaba448b835a11a5fd527696bbe5911382d318f4d9ac3721ff1b4b63d5`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/agenda.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh agenda "$destino" b3fe2fdeb2c4a98551c8891a9d14851e0ab424cd
python3 -B scripts/metal/record.py agenda "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
