# FUT-05

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_recall.rs>) executou a [ficha FUT-05](<../../engineering/society-dag.md#fut-05>) na revisão `7416e1313699b841b801eb098e73fa015faaa6d8`, sobre a base `02b1fe3b1f7a4436b3b4f6ead98d2ea4102786ca`. A árvore ensaiada foi `94f1f59f9425543d84446232a8c6607d78aa41c7`.

A [evocação privada](<../../engineering/native-recall.md>) usa o programa 5 de HCS1. A GPU liga cada episódio a uma percepção da biografia da pessoa, calcula a precisão no corte e escolhe os episódios que participam da decisão.

- T1 · Ao discutir a dívida, o episódio antigo marcou 7.900 pontos e a refeição recente marcou 2.300. Ao mudar apenas o assunto, a refeição passou a 7.300 e a dívida a 2.900. A consulta com quatro pistas perdeu a correspondência da pessoa após o esquecimento do nome.
- T2 · Dez leituras da biografia e dez da memória conservaram episódios, agenda, decisões, sorteios e a próxima resposta de recusa. O evento 88 continuou pendente. Um segundo após a refeição, a precisão de 2.999 pontos já ocultava o lugar.
- T3 · A pessoa reconheceu o autor 8 na recepção. Duas ações concedidas permitiram contar o episódio novamente com recência de 10.000, sem revelar o nome perdido. A GPU recusou uma ação alheia e o reenvio da primeira causa. Após os relatos, consultar o nome e o lugar esquecidos produziu a mesma resposta e as mesmas notas que consultar uma pessoa e um lugar alheios. O fato técnico preservou o ator.

A sessão histórica permaneceu sob guarda do coordenador de confiança. O jogo recebeu a perspectiva privada corrente exclusivamente da memória. Os testes offline adulteraram um nome com precisão 4.996 e compromisso, lugar e valor com precisão 2.999. O decodificador recusou quadros incompatíveis, inclusive durante a recepção.

## Limites da evocação

Cada memória admite 64 episódios e 64 reforços. A resposta usa até oito lembranças e omite a proveniência técnica. A prova interpreta dois recibos de visitas como uma dívida e uma refeição. O impacto e o assunto são entradas tipadas. A escolha do próximo ato deixa o saldo e o inventário intactos. A reprodução em outro ramo requer os comandos e as entradas privadas nos cortes de origem.

## Prova física

O Apple M1 de 16 GiB executou 177 despachos e 177 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_history_v1` | 27 | 27 | 1 | 2.048 |
| `hc_society_v1` | 150 | 150 | 1 | 12.288 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 7.431.343 | Saída de referência |
| Instrumentado | 9.764.175 | Validação de shaders ativa a cada despacho |
| Balanço | 6.745.361 | Nenhum objeto próprio pendente |
| Medição | 7.305.002 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 22.364.160 bytes nas autorizações. A menor estimativa de memória disponível foi de 12.444.667.740 bytes. O dispositivo indicou um pico de 393.216 bytes e margem mínima de 12.884.508.672 bytes. O maior buffer vivo ocupou 12.288 bytes. A variação máxima foi de 0 bytes para uma reserva de até 16.384 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 720 µs e a última autorização chegou em até 427.433 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 369.854 | 176 | 3.410,5 | 3.851 |
| Contexto e pipeline, de 1 a 2 | 55.738 | 176 | 20.896 | 22.855 |
| Preparo do buffer e codificação, de 2 a 3 | 540 | 176 | 296 | 317 |
| Submissão até conclusão | 720 | 176 | 522 | 675 |
| Envio até a autorização 5 | 427.433 | 176 | 25.537 | 27.488 |
| Retorno de HCS1, de 96 a 5 | 51 | 149 | 39 | 47 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 17 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-05.txt>) tem SHA-256 `38dea8db9f232cfe00d92a00075c5ec33873c00306f941f6753df715e6a6de70`. A saída de referência tem SHA-256 `863442182b2132c30c3c0a6530b8ccb1cff5619ea778464c4ab97af4094c65b9`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/recall.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh recall "$destino" 02b1fe3b1f7a4436b3b4f6ead98d2ea4102786ca
python3 -B scripts/metal/record.py recall "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
