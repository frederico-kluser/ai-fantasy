# FUT-03

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_listeners.rs>) executou a [ficha FUT-03](<../../engineering/society-dag.md#fut-03>) na revisão `810c7711686fd9473e38bfa51151fe72123b6112`, sobre a base `8c52bf563410a229c18aedc9d498ce8c7f0f9bfc`. A árvore ensaiada foi `c128058fcea4a63980a5eeecf35b62c03c139c0b`.

A [escuta local](<../../engineering/native-listeners.md>) usa o programa 3 de HCS1. A GPU constrói a vizinhança por local, célula e pessoa. O mesmo consumidor compara a busca indexada com a enumeração exaustiva da GPU e verifica cada percepção.

- T1 · No mapa esparso as vizinhanças somaram 14 dos 56 pares dirigidos. A praça com 100 pessoas concentrou os 9.900 pares. A busca indexada e a exaustiva concordaram, inclusive junto às bordas.
- T2 · A fala 76 preservou o destinatário e as nove testemunhas potenciais. Com a porta aberta houve dez ouvintes confirmados. Com a porta fechada foram quatro. O sussurro restringiu o acesso sem duplicar a fala.
- T3 · Sem jogador, reordenar as presenças e distribuir as testemunhas em três ou nove páginas preservou as percepções e os sorteios individuais.

## Limites da vizinhança

A geometria usa o eixo local de FAL-02 e células de oito metros, até 100 pessoas por quadro. Uma rota comercial não cria audibilidade. Em praça cheia, o custo de avaliar a soma de todas as vizinhanças permanece quadrático.

## Divergência observada

Na revisão `b9899d305ae258dd8025b4b7b2ca345242f5c793`, o modo comum concluiu os 63 despachos. O primeiro despacho instrumentado completou o quadro, mas a validação do consumidor recusou a resposta. Uma consulta isolada repetiu a diferença nas três larguras. Apenas as posições 67 e 68, contadas a partir de zero, divergiram entre as 86 palavras. Para a testemunha 99 o canal e as tentativas passaram de 2 e 1 para 203071437 e 0. A palavra 1933661086 permaneceu igual.

A revisão seguinte reservou os três campos e publicou cada um diretamente, evitando reunir resultados de caminhos distintos num único agregado. O caso esparso agora exige o fragmento da fala 76 no instante 24 com uma tentativa e a palavra observada. A causa interna da divergência entre os pipelines não foi determinada.

Na revisão `72c60c4aa0c62fe2520e738f18d404a6e57e417c`, o quadro instrumentado passou a ser legível, mas os caminhos indexado e exaustivo perderam o fragmento de 99. O vetor congelado da primeira execução comum detectou a regressão. A consulta isolada nas três larguras confirmou a omissão. A nova revisão separa a identificação dos candidatos da passagem de sorteio e publicação na mesma thread da GPU.

Na revisão `01355d2e3166187b2ffb89de8b1c18a9b52f2010`, o caso de 99 passou. O consumidor rejeitou o décimo despacho instrumentado. Na presença de uma porta fechada, as pessoas de 4 a 9 receberam o canal 7, fora do domínio, e a contagem passou de 4 para 10. As três larguras reproduziram o desvio. A revisão ensaiada acumula a maior perda de alcance em todo o segmento e exige ausência de canal e sorteio para cada uma das seis pessoas.

## Prova física

O Apple M1 de 16 GiB executou 63 despachos e 63 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_society_v1` | 63 | 63 | 1 | 12.288 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 3.284.451 | Saída de referência |
| Instrumentado | 4.606.411 | Validação de shaders ativa a cada despacho |
| Balanço | 3.007.046 | Nenhum objeto próprio pendente |
| Medição | 2.792.390 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 22.118.400 bytes nas autorizações. A menor estimativa de memória disponível foi de 12.444.667.740 bytes. O dispositivo indicou um pico de 393.216 bytes e margem mínima de 12.884.508.672 bytes. O maior buffer vivo ocupou 12.288 bytes. A variação máxima foi de 0 bytes para uma reserva de até 16.384 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 3.850 µs e a última autorização chegou em até 421.196 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 366.816 | 62 | 3.410,5 | 3.770 |
| Contexto e pipeline, de 1 a 2 | 52.127 | 62 | 20.953,5 | 23.263 |
| Preparo do buffer e codificação, de 2 a 3 | 590 | 62 | 299 | 312 |
| Submissão até conclusão | 894 | 62 | 686 | 2.107 |
| Retorno de HCS1, de 96 a 5 | 93 | 62 | 40,5 | 48 |
| Envio até a autorização 5 | 421.196 | 62 | 25.868,5 | 28.687 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 15 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-03.txt>) tem SHA-256 `08fffa8fc88902e41c14878e0b1ff003b2f03fc1cb307081e4049d8840852bdc`. A saída de referência tem SHA-256 `f5947919d612925467f819f1d67c172dd3dd7946548c2a2f624c9652888960bb`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/listeners.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh listeners "$destino" 8c52bf563410a229c18aedc9d498ce8c7f0f9bfc
python3 -B scripts/metal/record.py listeners "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
