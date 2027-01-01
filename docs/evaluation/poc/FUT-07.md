# FUT-07

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_goals.rs>) executou a [ficha FUT-07](<../../engineering/society-dag.md#fut-07>) na revisão `c75009b5bcc4c7c5030775669596292451894ed2`, sobre a base `bd1b03a17e7ca9eee5ab12f75dbc586fded59e1a`. A árvore ensaiada foi `f12c2c61dbb89c7f20972e849a7333ba1e815beb`.

Os [objetivos de refeição](<../../engineering/native-goals.md>) usam o programa 7 de HCS1, as rotas dirigidas de MAP-02, a prudência privada e os eventos da agenda. O ensaio parte do segundo 100, com a pessoa 7 no lugar 1 e dez unidades de moeda.

- T1 · Ao fechar no segundo 700, a loja 11 perdeu para a 12, com conclusão em 520. Estender só o fechamento até 1.000 viabilizou a loja 11 no limite. Sua utilidade de 5.900 superou os 5.780 da concorrente. Repetir a consulta e inverter as tabelas conservou a rota 3, 5. Com prudência 300, o risco de 1.000 passou a 1.030.
- T2 · A porta de casa fechada consumiu 300 segundos até o lugar 3 e preservou a fome de 8.000 com resto 17. A pausa manteve a resolução e o sorteio. Do lugar 3 a pessoa seguiu pelo trecho 6 e obteve autorização no segundo 1.180. O atendimento não repetiu a viagem. Perder a reserva, alterar o preço, antecipar o fechamento ou interromper o passo impediu a autorização. Ao perder o saldo, a pessoa esperou até receber nova confirmação de duas unidades.
- T3 · Remover apenas a volta manteve a ida de 720 segundos e produziu espera até o segundo 2.000 no sentido oposto. Em outro ramo a rede real perdeu o último trecho. No vencimento da viagem, a pessoa estava no lugar 4. Replanejou ali uma ação de 30 segundos, até 850, sem nova viagem.

## Limites do planejamento

A descoberta de bloqueios acontece no vencimento do passo. A GPU mantém o tempo integral da tentativa e a última posição alcançável. A comparação usa até 16 alternativas conhecidas. Cada objetivo conserva até 64 passos. A operação autoriza o domínio responsável a agir, sem movimentar saldos ou reduzir a fome. A revisão durável, a reserva de recursos e a liquidação cabem aos respectivos responsáveis.

## Prova física

O Apple M1 de 16 GiB executou 213 despachos e 213 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_history_v1` | 84 | 84 | 1 | 2.048 |
| `hc_society_v1` | 129 | 129 | 1 | 12.288 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 8.427.432 | Saída de referência |
| Instrumentado | 10.221.231 | Validação de shaders ativa a cada despacho |
| Balanço | 8.058.018 | Nenhum objeto próprio pendente |
| Medição | 8.360.723 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 22.364.160 bytes nas autorizações. A menor estimativa de memória disponível foi de 12.960.063.815 bytes. O dispositivo indicou um pico de 393.216 bytes e margem mínima de 12.884.508.672 bytes. O maior buffer vivo ocupou 12.288 bytes. A variação máxima foi de 0 bytes para uma reserva de até 16.384 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 730 µs e a última autorização chegou em até 431.281 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 370.615 | 212 | 3.397,5 | 3.803 |
| Contexto e pipeline, de 1 a 2 | 58.665 | 212 | 20.868,5 | 23.319 |
| Preparo do buffer e codificação, de 2 a 3 | 529 | 212 | 295 | 310 |
| Submissão até conclusão | 730 | 212 | 519 | 677 |
| Retorno de HCS1, de 96 a 5 | 90 | 128 | 41 | 50 |
| Envio até a autorização 5 | 431.281 | 212 | 25.474,5 | 27.910 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 19 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-07.txt>) tem SHA-256 `952e674198135e9de03d14b517d9575380e90fbe8f78796e2016cee32afb4192`. A saída de referência tem SHA-256 `ea08becb888d781b13e2ad22989f08923b937211b90ae68aa8e952a95ea744be`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/goals.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh goals "$destino" bd1b03a17e7ca9eee5ab12f75dbc586fded59e1a
python3 -B scripts/metal/record.py goals "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
